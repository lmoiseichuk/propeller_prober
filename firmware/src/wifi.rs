//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The stand's Wi-Fi** (doc/protocol.md, "Transport": the Wi-Fi, Wi-Fi
//! defaults, Wi-Fi settings and Security rows): a WPA2 access point for at
//! most 4 stations, and nothing else. There is no station mode here, no
//! routing and no outbound connection: the radio is only ever put in access
//! point mode, and the network interface forwards nothing.
//!
//! ## How the radio is reached
//!
//! The P4 has no radio. The board's ESP32-C6 runs Espressif's esp_hosted slave
//! image and answers over SDIO, on the SDMMC host's slot 1 (GPIO14 to GPIO17
//! data, GPIO18 clock, GPIO19 command); GPIO54 is the C6's EN. The sdkconfig
//! sets them, and pinmap.rs lists them as `C6_*`, checked against it while
//! compiling. On the P4, esp_hosted carries the frames, and esp_wifi_remote
//! turns every `esp_wifi_*` call into a request to the C6 and waits for its
//! answer (a remote procedure call, RPC), so esp-idf-svc's `EspWifi` works as
//! on a chip with a radio of its own. Five things follow from that, and they
//! shape this file:
//!
//! - **Every `esp_wifi_*` call can wait for the C6**: up to 5 s for an answer,
//!   and the first, `esp_wifi_init`, resets the C6 and waits 1.5 s for it, or
//!   about 20 s for a C6 that never answers. None of it runs on the main
//!   loop, whose watchdog is 3 s: the Wi-Fi has a thread of its own, which
//!   the main loop asks with [`Wifi::turn_on`] and [`Wifi::turn_off`], and
//!   which publishes a [`Status`] that the main loop reads without waiting.
//! - **The bring-up runs as a job on the card's thread**
//!   ([`crate::drivers::card`]). The card and the C6 share the P4's one SDMMC
//!   host, and starting a slot rewrites the clock divider the two slots
//!   share, outside the driver's lock: the C6's start during a card transfer
//!   could break that transfer, and a card mount during the C6's traffic
//!   could break an SDIO transfer, which esp_hosted answers by restarting
//!   the board. On the card's thread no card work overlaps the C6's start.
//! - **Nothing of the Wi-Fi is ever dropped.** esp-idf-svc's `WifiDriver`
//!   deinitialises the radio when dropped and panics if the C6 does not
//!   answer that, and a panic restarts the board. So the running Wi-Fi lives
//!   in this thread for good, `wifi off` only stops the access point, and a
//!   bring-up that fails half-way leaks what it made with
//!   [`std::mem::forget`] rather than drop it.
//! - **One bring-up a boot.** The C6's start consumes the modem peripheral;
//!   once it has failed, the Wi-Fi stays down until the next restart.
//! - **esp_hosted's SDIO tasks would start at 22 on either core**, and once
//!   the link runs it answers a failed SDIO transfer by restarting the
//!   board. The first is mended: components/unpinned_tasks makes all of
//!   esp_hosted's tasks for core 0, the system's (crate::cores), away from
//!   the DShot line and the tower on core 1, and sdkconfig.defaults starts
//!   its SDIO tasks at 18, level with lwIP's, which the bring-up checks by
//!   name ([`HOSTED_PRIORITY`]); its two RPC tasks start at 5 and are left
//!   there. The second is why a card mount is refused while armed with the
//!   Wi-Fi on (console.rs).
//!
//! The access point's settings go to the C6 as ESP-IDF's own structure,
//! written field by field (`configure`), rather than through esp-idf-svc's
//! `set_configuration`, which prints the configuration, the passphrase in
//! it, when its debug log is on.
//!
//! ## The captive portal
//!
//! The access point's DHCP server names the stand as the DNS server, and
//! [`crate::dns`]'s responder, started with the access point and stopped with
//! it by `wifi off`, answers every name with the stand's address; web.rs
//! redirects a request for a page, made to any other host name, to the home
//! page at the stand's address. A phone's captive-portal check then finds a
//! portal, and opens the home page by itself. The web server and the telnet
//! console start once, at the first start, and run on through `wifi off`,
//! their clients closed.
//!
//! ## The settings
//!
//! The name, the passphrase, the channel, the power and the address live in
//! the P4's NVS, namespace `wifi`, and never on the card ([`Settings`]). A
//! change made with `wifi set` or `wifi defaults` waits for the next restart;
//! `wifi off` and `wifi on` act at once and are kept. The C6 keeps no Wi-Fi
//! settings of its own: its driver is started with its NVS off.
//!
//! **The passphrase is never printed.** [`Settings`] has no `Debug`, its
//! passphrase is private to this file, and it leaves it only inside the join
//! code ([`JoinCodes`]), which the screen draws.
//!
//! ## The DEVID
//!
//! The default name is `propeller_<DEVID>` and the default passphrase
//! `++<DEVID>++`, DEVID being the last four hexadecimal digits of the access
//! point's MAC address, the one a phone sees. That MAC is the C6's, read from it once its driver runs: the P4's
//! eFuse holds no Wi-Fi MAC, and `esp_read_mac` answers an error for one. The
//! DEVID is kept in NVS too, so that `wifi status` can name the network on a
//! boot that leaves the Wi-Fi off.
//!
//! ## Wi-Fi off from boot
//!
//! A software restart resets the P4 but not the C6, which would go on
//! beaconing the previous boot's network. esp_hosted resets it when the
//! Wi-Fi starts; when it does not start, this file holds GPIO54 low, the C6
//! in reset, until a `wifi on`. ESP-Hosted 3 would start the C6 itself
//! before app_main, and then lose it to that hold: sdkconfig.defaults turns
//! its own start off, and [`start_access_point`] starts it instead.

use std::ffi::CStr;
use std::net::Ipv4Addr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::gpio::{AnyIOPin, Output, PinDriver};
use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::ipv4::{self, Mask, RouterConfiguration, Subnet};
use esp_idf_svc::netif::{EspNetif, NetifConfiguration, NetifStack};
use esp_idf_svc::sys::{self, esp, EspError};
use esp_idf_svc::wifi::{BlockingWifi, EspWifi, WifiDeviceId, WifiDriver};
use screen::QrGrid;

use crate::channels::{self, Receiver, Sender};
use crate::cores;
use crate::dns;
use crate::drivers::card;
use crate::drivers::dshot::LINE;
use crate::journal;
use crate::lines;
use crate::pinmap;
use crate::placement::{self, Stack};
use crate::report;
use crate::telnet;
use crate::web;

// --- the defaults (protocol.md, "Wi-Fi defaults") ----------------------------------

/// **The default passphrase is the DEVID between these**: `++A1B2++` on the
/// network `propeller_A1B2` (protocol.md, "Wi-Fi defaults"). Different on
/// every stand, but no secret -- anyone who knows the rule reads it off the
/// network's name -- so changed at bring-up. Eight characters, WPA2's least;
/// a passphrase set with `wifi set` takes 12 or more ([`SHORTEST_PASSPHRASE`]).
const AROUND_THE_DEVID: &str = "++";

/// Channel 9, clear of 1, 6 and 11, the channels most networks nearby take;
/// at 20 dBm, which carries a download at over 1 MB/s a room away where
/// 8 dBm carried about 120 KB/s (protocol.md, "Wi-Fi defaults").
const DEFAULT_CHANNEL: u8 = 9;
const DEFAULT_POWER_DBM: u8 = 20;

/// 192.168.71.1, clear of the 192.168.1.x most home routers use.
const DEFAULT_ADDRESS: Ipv4Addr = Ipv4Addr::new(192, 168, 71, 1);

/// The default name, before its DEVID.
const NAME_PREFIX: &str = "propeller_";

// --- the limits of the settings ------------------------------------------------------

/// An SSID is at most 32 bytes.
const LONGEST_NAME: usize = 32;

/// A WPA2 passphrase is 8 to 63 characters; protocol.md asks for 12 or more.
const SHORTEST_PASSPHRASE: usize = 12;
const LONGEST_PASSPHRASE: usize = 63;

/// Channels 1 to 11: the 2.4 GHz channels every country allows, so every
/// phone sees the network without a country being set.
const CHANNELS: core::ops::RangeInclusive<u8> = 1..=11;

/// The power in dBm: 2 to 20, the range the C6's driver takes.
const POWERS_DBM: core::ops::RangeInclusive<u8> = 2..=20;

/// Stations at once (protocol.md: at most 4).
const MAX_STATIONS: u8 = 4;

// --- NVS -----------------------------------------------------------------------------

/// The namespace, and its keys (each at most 15 characters, as NVS allows).
const NAMESPACE: &CStr = c"wifi";
const KEY_NAME: &CStr = c"name";
const KEY_PASSPHRASE: &CStr = c"passphrase";
const KEY_CHANNEL: &CStr = c"channel";
const KEY_POWER: &CStr = c"power_dbm";
const KEY_ADDRESS: &CStr = c"address";
const KEY_OFF: &CStr = c"off";
/// The access point's MAC's last two bytes, as learned at the last start.
const KEY_DEVID: &CStr = c"devid";

/// **Why NVS is refused to the calling thread**, if it is: `what`, refused on a thread whose stack
/// is in PSRAM (crate::placement, "Threads on PSRAM stacks"). Every NVS read and write is a flash
/// operation, which turns the cache off, and PSRAM with it; ESP-IDF stops the board at an
/// assertion when the task making one has its stack in PSRAM. None reaches NVS today -- the main
/// loop, the Wi-Fi's thread and the card's thread do, all on internal stacks -- so this stops a
/// call added later, from a web page's handler, say, with a refusal in place of a restart. One
/// register read; the reason's text is made only for a refusal.
fn nvs_refusal(what: &str) -> Option<String> {
    match placement::stack_in_psram() {
        true => Some(format!("{what} refused: NVS is never reached from a thread whose stack is in PSRAM, as it turns the cache off")),
        false => None,
    }
}

// --- the thread and its waits ----------------------------------------------------------

/// The Wi-Fi thread's stack: it waits, stops and starts the access point,
/// and starts the web server; the bring-up itself runs on the card's thread.
const STACK_BYTES: usize = 8 * 1024;

/// How long the access point is given to say it started, or stopped.
const START_TIMEOUT: Duration = Duration::from_secs(10);
const STOP_TIMEOUT: Duration = Duration::from_secs(10);

/// The largest QR version the join code may take (protocol.md, "The screen").
const LARGEST_CODE_VERSION: u8 = 10;

/// esp_hosted's SDIO tasks on the P4, by the names they are created with
/// (ESP-Hosted 3.1.0, eh_host_bus_sdio.c), at
/// CONFIG_ESP_HOSTED_HOST_DEFLT_TASK_PRIORITY (sdkconfig.defaults); set
/// again here, and a later ESP-Hosted that renames them shows as a smaller
/// count in the Wi-Fi's start event. Its two RPC tasks, `eh_rpc_rx` and
/// `eh_rpc_tx`, start at 5, as ESP-Hosted makes them, and are left there:
/// they carry its requests and events, not the frames.
const HOSTED_TASKS: [&CStr; 4] = [c"sdio_rx_buf", c"sdio_read", c"sdio_process_rx", c"sdio_write"];

/// The priority they are set to: level with lwIP's (18), under esp_timer's
/// (22), above the card's thread, the web server's and the display's, on
/// core 0, where every one of them runs (crate::cores). The DShot line, the
/// tower and the microphones are on core 1, which a burst of Wi-Fi traffic
/// never reaches; every test of the Wi-Fi ran at this priority.
const HOSTED_PRIORITY: u32 = 18;

// --- the settings ----------------------------------------------------------------------

/// **The network's settings**, as NVS keeps them (protocol.md, "Wi-Fi
/// settings").
///
/// **No `Debug`, and the passphrase private**, on purpose: the passphrase is
/// never logged, so nothing outside this file can print it, even by
/// mistake. `PartialEq` compares it, which tells whether a restart is
/// pending without showing it.
#[derive(Clone, PartialEq)]
pub struct Settings {
    /// The network's name; `None` for the default, `propeller_<DEVID>`.
    pub name: Option<String>,
    /// The passphrase; `None` for the default, `++<DEVID>++`.
    passphrase: Option<String>,
    pub channel: u8,
    pub power_dbm: u8,
    /// The access point's own address; its network is the /24 around it.
    pub address: Ipv4Addr,
    /// `wifi off`: the stand on USB alone, kept until `wifi on`.
    pub off: bool,
}

impl Settings {
    /// Every setting at its default.
    fn defaults() -> Settings {
        Settings {
            name: None,
            passphrase: None,
            channel: DEFAULT_CHANNEL,
            power_dbm: DEFAULT_POWER_DBM,
            address: DEFAULT_ADDRESS,
            off: false,
        }
    }

    /// **The settings kept in NVS**, each one missing, or no longer valid,
    /// taken at its default. Reads only: safe while armed.
    pub fn load() -> Settings {
        let mut settings = Settings::defaults();
        // A guard clause: the defaults, said in a warning, on a thread that may not reach NVS.
        if let Some(why) = nvs_refusal("reading the Wi-Fi's settings") {
            lines::warning("wifi", &why);
            return settings;
        }
        // A namespace never written cannot be opened read-only (NVS answers
        // ESP_ERR_NVS_NOT_FOUND): every setting is then its default.
        let stored = match nvs::Namespace::open_readonly(NAMESPACE) {
            Ok(stored) => stored,
            Err(_) => return settings,
        };
        if let Some(name) = read_text(&stored, KEY_NAME, LONGEST_NAME) {
            if check_name(&name).is_ok() {
                settings.name = Some(name);
            }
        }
        if let Some(passphrase) = read_text(&stored, KEY_PASSPHRASE, LONGEST_PASSPHRASE) {
            if check_passphrase(&passphrase).is_ok() {
                settings.passphrase = Some(passphrase);
            }
        }
        if let Some(channel) = stored.get_u32(KEY_CHANNEL) {
            // `u8::try_from` refuses a value that does not fit, rather than
            // keeping its low byte as `as u8` would.
            if let Ok(channel) = u8::try_from(channel) {
                if CHANNELS.contains(&channel) {
                    settings.channel = channel;
                }
            }
        }
        if let Some(power) = stored.get_u32(KEY_POWER) {
            if let Ok(power) = u8::try_from(power) {
                if POWERS_DBM.contains(&power) {
                    settings.power_dbm = power;
                }
            }
        }
        if let Some(address) = stored.get_u32(KEY_ADDRESS) {
            let address = Ipv4Addr::from(address);
            if check_address(address).is_ok() {
                settings.address = address;
            }
        }
        if let Some(off) = stored.get_u32(KEY_OFF) {
            settings.off = off != 0;
        }
        settings
    }

    /// **Keep these settings in NVS**, for the next restart: every key
    /// written, then a commit. A setting at its default is erased rather
    /// than written, so the defaults move with the firmware.
    ///
    /// ESP-IDF's NVS writes each key as it is set, so a power cut half-way
    /// could leave some settings new and some old: `wifi status` and the
    /// screen's codes then show what the board took.
    ///
    /// **A flash write stalls both cores for a moment**, their caches off:
    /// the console refuses it while the ESC is armed.
    pub fn store(&self) -> Result<(), String> {
        if let Some(why) = nvs_refusal("keeping the Wi-Fi's settings") {
            return Err(why);
        }
        let stored = match nvs::Namespace::open(NAMESPACE) {
            Ok(stored) => stored,
            Err(error) => return Err(format!("NVS did not open: {error}")),
        };
        match write_settings(&stored, self) {
            Ok(()) => Ok(()),
            Err(error) => Err(format!("NVS did not take the settings: {error}")),
        }
    }

    /// **Change one setting**, as `wifi set` names it, after checking it. The
    /// reason for a refusal never repeats a passphrase.
    pub fn change(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "name" => {
                check_name(value)?;
                self.name = Some(value.to_string());
            }
            "passphrase" => {
                check_passphrase(value)?;
                self.passphrase = Some(value.to_string());
            }
            "channel" => {
                let channel = match value.parse::<u8>() {
                    Ok(channel) if CHANNELS.contains(&channel) => channel,
                    _ => return Err(format!("channel is {} to {}", CHANNELS.start(), CHANNELS.end())),
                };
                self.channel = channel;
            }
            "power_dbm" => {
                let power = match value.parse::<u8>() {
                    Ok(power) if POWERS_DBM.contains(&power) => power,
                    _ => return Err(format!("power_dbm is {} to {}", POWERS_DBM.start(), POWERS_DBM.end())),
                };
                self.power_dbm = power;
            }
            "address" => {
                let address = match value.parse::<Ipv4Addr>() {
                    Ok(address) => address,
                    Err(_) => return Err(format!("{value} is not an IPv4 address, as 192.168.71.1")),
                };
                check_address(address)?;
                self.address = address;
            }
            _ => return Err(format!("no setting {key}: name, passphrase, channel, power_dbm, address")),
        }
        Ok(())
    }

    /// The network's name these settings give: the one set, or the default
    /// with the DEVID, when the DEVID is known.
    pub fn network_name(&self) -> Option<String> {
        match &self.name {
            Some(name) => Some(name.clone()),
            None => match known_devid() {
                Some(devid) => Some(default_name(&devid)),
                None => None,
            },
        }
    }

    /// The passphrase these settings give the network of this DEVID: the one
    /// set, or the default. Private, as the field is: it leaves this file
    /// only inside the access point's settings and the join code.
    fn passphrase_for(&self, devid: &str) -> String {
        match &self.passphrase {
            Some(passphrase) => passphrase.clone(),
            None => default_passphrase(devid),
        }
    }

    /// Whether the radio side of two settings differs: what a restart would
    /// change. `off` is left out, since `wifi off` and `wifi on` act at once.
    fn differs_from(&self, other: &Settings) -> bool {
        self.name != other.name
            || self.passphrase != other.passphrase
            || self.channel != other.channel
            || self.power_dbm != other.power_dbm
            || self.address != other.address
    }
}

/// `wifi defaults`: every setting but `off` back to its default for the next
/// restart, by erasing its key.
pub fn store_defaults() -> Result<(), String> {
    if let Some(why) = nvs_refusal("erasing the Wi-Fi's settings") {
        return Err(why);
    }
    let stored = match nvs::Namespace::open(NAMESPACE) {
        Ok(stored) => stored,
        Err(error) => return Err(format!("NVS did not open: {error}")),
    };
    match erase_settings(&stored) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!("NVS did not take the defaults: {error}")),
    }
}

/// Erase every setting's key but `off`'s, then commit. `?` returns the first
/// error at once, and the keys after it are left as they were.
fn erase_settings(stored: &nvs::Namespace) -> Result<(), EspError> {
    for key in [KEY_NAME, KEY_PASSPHRASE, KEY_CHANNEL, KEY_POWER, KEY_ADDRESS] {
        stored.erase_key(key)?;
    }
    stored.commit()
}

/// `wifi on` and `wifi off`: the `off` setting alone, kept at once.
pub fn store_off(off: bool) -> Result<(), String> {
    if let Some(why) = nvs_refusal("keeping `wifi on` or `wifi off`") {
        return Err(why);
    }
    match nvs::set_u32(NAMESPACE, KEY_OFF, off as u32) {
        true => Ok(()),
        false => Err("NVS did not take the setting".to_string()),
    }
}

/// Write each setting into the open namespace, then commit; `?` returns the
/// first error at once, and the keys after it are left as they were.
fn write_settings(stored: &nvs::Namespace, settings: &Settings) -> Result<(), EspError> {
    match &settings.name {
        Some(name) => stored.set_blob(KEY_NAME, name.as_bytes())?,
        None => stored.erase_key(KEY_NAME)?,
    }
    match &settings.passphrase {
        Some(passphrase) => stored.set_blob(KEY_PASSPHRASE, passphrase.as_bytes())?,
        None => stored.erase_key(KEY_PASSPHRASE)?,
    }
    stored.set_u32(KEY_CHANNEL, settings.channel as u32)?;
    stored.set_u32(KEY_POWER, settings.power_dbm as u32)?;
    // `u32::from` gives the address as one big-endian number: 192.168.71.1
    // is 0xC0A84701.
    stored.set_u32(KEY_ADDRESS, u32::from(settings.address))?;
    stored.set_u32(KEY_OFF, settings.off as u32)?;
    stored.commit()
}

/// A text kept as a blob, if it is there, fits and is UTF-8.
fn read_text(stored: &nvs::Namespace, key: &CStr, longest: usize) -> Option<String> {
    let bytes = stored.get_blob(key, longest)?;
    String::from_utf8(bytes).ok()
}

/// A name: 1 to 32 printable ASCII characters. A console line has no spaces
/// in a value, so a name has none.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.len() > LONGEST_NAME {
        return Err(format!("a name is 1 to {LONGEST_NAME} characters"));
    }
    if !name.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err("a name is printable ASCII, without spaces".to_string());
    }
    Ok(())
}

/// A passphrase: 12 to 63 printable ASCII characters. The answer never
/// repeats it.
fn check_passphrase(passphrase: &str) -> Result<(), String> {
    if passphrase.len() < SHORTEST_PASSPHRASE || passphrase.len() > LONGEST_PASSPHRASE {
        return Err(format!("a passphrase is {SHORTEST_PASSPHRASE} to {LONGEST_PASSPHRASE} characters"));
    }
    if !passphrase.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err("a passphrase is printable ASCII, without spaces".to_string());
    }
    Ok(())
}

/// An address: a private one (10.x, 172.16-31.x, 192.168.x), neither the
/// first nor the last of its /24, which are the network's own.
fn check_address(address: Ipv4Addr) -> Result<(), String> {
    if !address.is_private() {
        return Err(format!("{address} is not a private address: 10.x.x.x, 172.16-31.x.x or 192.168.x.x"));
    }
    let last = address.octets()[3];
    if last == 0 || last == 255 {
        return Err(format!("{address} is its network's own address: the last number is 1 to 254"));
    }
    Ok(())
}

/// The default name for a DEVID.
fn default_name(devid: &str) -> String {
    format!("{NAME_PREFIX}{devid}")
}

/// The default passphrase for a DEVID: `++A1B2++`, always 8 characters, as
/// a DEVID is always 4.
fn default_passphrase(devid: &str) -> String {
    format!("{AROUND_THE_DEVID}{devid}{AROUND_THE_DEVID}")
}

/// The DEVID of a MAC address: its last two bytes in upper-case
/// hexadecimal, "A1B2".
fn devid_of(mac: &[u8; 6]) -> String {
    format!("{:02X}{:02X}", mac[4], mac[5])
}

/// The DEVID as learned at the last start, from NVS: `None` until the
/// Wi-Fi has run once.
fn known_devid() -> Option<String> {
    if let Some(why) = nvs_refusal("reading the DEVID") {
        lines::warning("wifi", &why);
        return None;
    }
    let kept = nvs::get_u32(NAMESPACE, KEY_DEVID)?;
    let bytes = kept.to_be_bytes();
    Some(format!("{:02X}{:02X}", bytes[2], bytes[3]))
}

/// Keep the DEVID in NVS, written only when it changed: once per board.
fn keep_devid(mac: &[u8; 6]) {
    let devid = u32::from_be_bytes([0, 0, mac[4], mac[5]]);
    if let Some(why) = nvs_refusal("keeping the DEVID") {
        lines::warning("wifi", &why);
        return;
    }
    if nvs::get_u32(NAMESPACE, KEY_DEVID) == Some(devid) {
        return;
    }
    // A flash write stops both cores' code in flash for a while: never while
    // frames go to the ESC. The next bring-up writes it.
    if LINE.sending.load(Ordering::Relaxed) {
        return;
    }
    if !nvs::set_u32(NAMESPACE, KEY_DEVID, devid) {
        lines::warning("wifi", "the DEVID was not kept in NVS: wifi status names the network only while it runs");
    }
}

// --- what the console and the screen read --------------------------------------------

/// Set once the C6's start has begun this boot, and never cleared: from then
/// on its SDIO link may carry traffic in any state, and a card mount, which
/// rewrites the clock the two slots share, can break one of its transfers.
static LINK_STARTED: AtomicBool = AtomicBool::new(false);

/// Whether the C6's link has started this boot (drivers/card.rs, "The shared
/// host"): `card mount` is refused while frames go to the ESC once it has.
pub fn link_started() -> bool {
    LINK_STARTED.load(Ordering::Acquire)
}

/// The Wi-Fi's state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// Off by its setting since boot: the C6 held in reset.
    Off,
    /// Being brought up.
    Starting,
    /// The access point runs.
    Running,
    /// Stopped by `wifi off` after it ran.
    Stopped,
    /// It did not start this boot; a `wifi` warning said why.
    Failed,
}

impl State {
    /// The word `wifi status` gives.
    pub fn word(&self) -> &'static str {
        match self {
            State::Off => "off",
            State::Starting => "starting",
            State::Running => "on",
            State::Stopped => "off",
            State::Failed => "failed",
        }
    }
}

/// **The screen's two codes**, made when the access point starts from the
/// settings in use and kept in RAM only (protocol.md, "The screen"): the
/// join code, which carries the passphrase, and the page's code.
#[derive(PartialEq)]
pub struct JoinCodes {
    /// `WIFI:T:WPA;S:<name>;P:<passphrase>;;`, as a QR code.
    pub join: QrGrid,
    /// The home page's address, as a QR code.
    pub page: QrGrid,
    /// The network's name, printed under the codes.
    pub network: String,
    /// The home page's address, `http://192.168.71.1/`, printed too.
    pub address: String,
}

/// **The Wi-Fi as its thread last published it.** Cloned out by
/// [`status`]: the codes are shared through an `Arc`, a counted pointer,
/// so a copy costs no QR code.
#[derive(Clone)]
pub struct Status {
    pub state: State,
    /// The network's name in use: `None` while the DEVID is not known.
    pub name: Option<String>,
    /// The settings this boot started with, the passphrase left out.
    pub channel: u8,
    pub power_dbm: u8,
    pub address: Ipv4Addr,
    /// The power the C6 reports it transmits at, in quarter dBm, once the
    /// access point has run.
    pub power_quarter_dbm: Option<i8>,
    /// The screen's codes, once the access point has run.
    pub codes: Option<Arc<JoinCodes>>,
}

impl Status {
    /// The home page's address, as the screen prints it and its code holds.
    pub fn page_address(&self) -> String {
        format!("http://{}/", self.address)
    }
}

/// The last published status; `None` until [`spawn`] has run.
static STATUS: Mutex<Option<Status>> = Mutex::new(None);

/// The settings this boot started with, the passphrase included: kept here,
/// out of [`Status`], for [`restart_pending`] alone.
static BOOT_SETTINGS: Mutex<Option<Settings>> = Mutex::new(None);

/// A lock that is taken even when poisoned, as readings.rs takes its own:
/// what it guards is plain values a panic cannot leave half-built.
fn take<T>(mutex: &'static Mutex<T>) -> MutexGuard<'static, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// A copy of the Wi-Fi's status: `None` when the Wi-Fi's thread never
/// started.
pub fn status() -> Option<Status> {
    take(&STATUS).clone()
}

/// Whether the settings kept in NVS differ from those this boot runs with:
/// `wifi status`'s `restart_pending`. Reads NVS.
pub fn restart_pending() -> bool {
    let boot = take(&BOOT_SETTINGS).clone();
    match boot {
        Some(boot) => Settings::load().differs_from(&boot),
        None => false,
    }
}

/// Whether the passphrase kept for the next restart differs from the one this boot runs with:
/// `wifi status` says so while a restart is pending, and never shows either. Reads NVS.
pub fn passphrase_changes() -> bool {
    let boot = take(&BOOT_SETTINGS).clone();
    match boot {
        Some(boot) => Settings::load().passphrase != boot.passphrase,
        None => false,
    }
}

/// Publish a change of the status, made by `change` under the lock.
fn publish(change: impl FnOnce(&mut Status)) {
    let mut status = take(&STATUS);
    if let Some(status) = status.as_mut() {
        change(status);
    }
}

// --- the main loop's handle ------------------------------------------------------------

/// What the main loop asks of the Wi-Fi's thread.
enum Request {
    On,
    Off,
    Scan(ScanRequest),
}

/// **`wifi scan`'s request**: the channels to listen on, how long in all,
/// and who asked, whose lines the answer goes to.
pub struct ScanRequest {
    pub from: u8,
    pub to: u8,
    pub duration_ms: u32,
    pub recipients: web::Recipients,
}

/// Set while a scan runs: the stand's network pauses while the radio
/// listens on other channels, and the browsers' pong rule waits
/// (console.rs).
static SCANNING: AtomicBool = AtomicBool::new(false);

/// Whether a scan runs now.
pub fn scanning() -> bool {
    SCANNING.load(Ordering::Acquire)
}

/// The longest a scan listens on one channel: ESP-IDF says longer may lose
/// a station's link, and the stand's own network waits meanwhile.
const LONGEST_LISTEN_MS: u32 = 1500;

/// How long the radio goes back to the stand's own channel between two
/// channels listened to, in ms: its browsers' frames get through.
const HOME_CHANNEL_MS: u8 = 100;

/// **The main loop's way to the Wi-Fi's thread.** Each request is queued and
/// answered there, in order; what came of it shows in [`status`] and in the
/// thread's own `event` and `warning` lines.
pub struct Wifi {
    requests: Sender<Request>,
}

impl Wifi {
    /// `wifi on`: start the access point now. `false` when the Wi-Fi's thread
    /// has gone.
    pub fn turn_on(&self) -> bool {
        self.requests.send(Request::On).is_ok()
    }

    /// `wifi off`: close every browser and stop the access point now.
    pub fn turn_off(&self) -> bool {
        self.requests.send(Request::Off).is_ok()
    }

    /// `wifi scan`: listen on the channels and say which is quietest. The
    /// answer comes from the Wi-Fi's thread once the scan is done.
    pub fn scan(&self, request: ScanRequest) -> bool {
        self.requests.send(Request::Scan(request)).is_ok()
    }
}

/// **Start the Wi-Fi's thread**, which reads the settings and, unless the
/// Wi-Fi is off, brings the access point up as the card's thread's next job.
///
/// **Called by [`crate::console::Stand::new`] after its boot job**, which
/// then runs first on the card's thread: config.json is read before the C6
/// is started, and the start's 2-3 s do not delay it. Without a card thread
/// the bring-up runs on the Wi-Fi's own: no card work can then collide with
/// it.
///
/// The system event loop, which carries the Wi-Fi's events, is taken here,
/// once; the C6's EN, pinmap.rs's `C6_ENABLE`, is made here too. `None`, with
/// the `wifi` warning saying why, when the Wi-Fi cannot start: USB only.
pub fn spawn(modem: Modem<'static>, card_jobs: Option<card::Jobs>) -> Option<Wifi> {
    let sysloop = match EspSystemEventLoop::take() {
        Ok(sysloop) => sysloop,
        Err(error) => {
            lines::warning("wifi", &format!("the system event loop is not available ({error}): USB only"));
            return None;
        }
    };
    // SAFETY: C6_ENABLE is the Wi-Fi's alone, made once, here, which only
    // Stand::new calls (pinmap.rs, "Pins made from their numbers"). Never None:
    // pinmap.rs holds it to the sdkconfig's, which ESP-Hosted drives.
    let c6_enable = match unsafe { pinmap::take(pinmap::C6_ENABLE, "C6_ENABLE") } {
        Ok(pin) => Some(pin),
        Err(_) => None,
    };
    match spawn_thread(modem, c6_enable, sysloop, card_jobs) {
        Ok(wifi) => Some(wifi),
        Err(error) => {
            lines::warning("wifi", &format!("{error}: USB only"));
            None
        }
    }
}

/// The thread itself, for [`spawn`]: why it did not start, in words.
fn spawn_thread(
    modem: Modem<'static>,
    c6_enable: Option<AnyIOPin<'static>>,
    sysloop: EspSystemEventLoop,
    card_jobs: Option<card::Jobs>,
) -> Result<Wifi, String> {
    let settings = Settings::load();
    *take(&BOOT_SETTINGS) = Some(settings.clone());
    *take(&STATUS) = Some(Status {
        state: match settings.off {
            true => State::Off,
            false => State::Starting,
        },
        name: settings.network_name(),
        channel: settings.channel,
        power_dbm: settings.power_dbm,
        address: settings.address,
        power_quarter_dbm: None,
        codes: None,
    });

    let (requests, incoming) = channels::channel();
    let radio = Radio {
        modem: Some(modem),
        c6_enable,
        c6_held: None,
        sysloop,
        card_jobs,
        settings,
        running: None,
        on: false,
    };
    // On core 0, the system's (crate::cores), at pthread's default priority,
    // on an internal stack, as it reads and writes NVS (crate::placement).
    let spawned = placement::spawn("wifi", c"wifi", STACK_BYTES, placement::DEFAULT_PRIORITY, cores::SYSTEM, Stack::Internal, move || {
        run(radio, incoming)
    });
    match spawned {
        Ok(_) => Ok(Wifi { requests }),
        Err(error) => Err(format!("the Wi-Fi's thread did not start: {error}")),
    }
}

// --- the Wi-Fi's thread ---------------------------------------------------------------

/// Everything the Wi-Fi's thread holds.
struct Radio {
    /// The modem peripheral, until the one bring-up of this boot takes it.
    modem: Option<Modem<'static>>,
    /// The C6's EN, pinmap.rs's `C6_ENABLE`, until it is held low or the
    /// bring-up lets esp_hosted drive it.
    c6_enable: Option<AnyIOPin<'static>>,
    /// GPIO54 driven low: the C6 kept in reset while the Wi-Fi is off from
    /// boot. Dropping the driver lets the pin go, and the board's pull-up
    /// then lets the C6 start.
    c6_held: Option<PinDriver<'static, Output>>,
    sysloop: EspSystemEventLoop,
    card_jobs: Option<card::Jobs>,
    /// This boot's settings.
    settings: Settings,
    /// The access point, once it has started this boot; kept for good.
    running: Option<Running>,
    /// Whether the access point runs now: `wifi on` and `wifi off` twice in a
    /// row do nothing the second time.
    on: bool,
}

/// A running Wi-Fi: never dropped (the module's notes).
struct Running {
    wifi: BlockingWifi<EspWifi<'static>>,
    /// The network's name, with its DEVID.
    name: String,
    /// The passphrase in use, the default one made from the DEVID too: for
    /// the screen's join code, and never printed.
    passphrase: String,
}

/// The thread: the start, or the C6 held, then each request in turn.
fn run(mut radio: Radio, incoming: Receiver<Request>) {
    match radio.settings.off {
        true => radio.hold_c6_in_reset(),
        false => radio.start(),
    }
    // A `for` over a Receiver waits for each request in turn; it ends only
    // when the main loop's `Wifi` has gone, which the firmware never does.
    for request in incoming {
        match request {
            Request::On => radio.start(),
            Request::Off => radio.stop(),
            Request::Scan(request) => radio.scan(request),
        }
    }
    // Not reached; but should it be, the Wi-Fi is forgotten, not dropped,
    // and the thread parks for good.
    std::mem::forget(radio);
    loop {
        std::thread::park();
    }
}

impl Radio {
    /// Hold GPIO54 low, so that the C6 stays in reset, and say it.
    fn hold_c6_in_reset(&mut self) {
        let Some(pin) = self.c6_enable.take() else {
            return;
        };
        let enable = pinmap::gpio_words(pinmap::C6_ENABLE);
        match PinDriver::output(pin) {
            Ok(mut driver) => {
                match driver.set_low() {
                    Ok(()) => {}
                    Err(error) => lines::warning("wifi", &format!("{enable} not set low ({error}): the C6 may run on")),
                }
                self.c6_held = Some(driver);
            }
            Err(error) => lines::warning("wifi", &format!("{enable} not taken ({error}): the C6 may run on")),
        }
        event("the Wi-Fi is off: the stand is on USB alone until wifi on");
    }

    /// **`wifi scan`**, answered to whoever asked.
    fn scan(&mut self, request: ScanRequest) {
        // `lines::to` sends this thread's lines to the asker while it runs.
        lines::to(request.recipients, || {
            if !self.on {
                lines::error("wifi", "refused", "the access point does not run: there is no radio to listen with");
                return;
            }
            SCANNING.store(true, Ordering::Release);
            let started = Instant::now();
            let heard = listen(request.from, request.to, request.duration_ms);
            // Silence during the scan was the scan's: every browser counts as
            // heard now, and the pong rule resumes from here.
            web::forgive_silence();
            SCANNING.store(false, Ordering::Release);
            match heard {
                Ok(heard) => report(&heard, request.from, request.to, self.settings.channel, started.elapsed()),
                Err(why) => lines::error("wifi", "refused", &format!("the scan failed: {why}")),
            }
        });
    }

    /// Start the access point: brought up the first time this boot, started
    /// again after a `wifi off`.
    fn start(&mut self) {
        if self.on {
            return;
        }
        if let Some(running) = self.running.as_mut() {
            publish(|status| status.state = State::Starting);
            match start_and_wait(&mut running.wifi) {
                Ok(()) => {
                    let power = set_power(self.settings.power_dbm);
                    start_dns(self.settings.address);
                    publish(|status| {
                        status.state = State::Running;
                        status.power_quarter_dbm = power;
                    });
                    self.on = true;
                    event(&format!("access point {} started again", running.name));
                }
                Err(error) => {
                    publish(|status| status.state = State::Stopped);
                    lines::warning("wifi", &format!("the access point did not start again ({error}): USB only"));
                }
            }
            return;
        }
        let Some(modem) = self.modem.take() else {
            lines::warning("wifi", "the Wi-Fi did not start this boot: restart the board to try again; USB only");
            return;
        };
        self.bring_up(modem);
    }

    /// **The first start of this boot**: the C6 started and the access point
    /// configured, on the card's thread, then the web server.
    fn bring_up(&mut self, modem: Modem<'static>) {
        publish(|status| status.state = State::Starting);
        // GPIO54 let go, if this boot held it: esp_hosted drives it from now
        // on, and resets the C6 with it. The driver is forgotten, not
        // dropped: esp-idf-hal 0.47's drop takes the pin out of the GPIO
        // interrupt service, whose tables on the P4 stop at GPIO53, and with
        // the service running (the cell subscribes the HX711's data pin) the
        // drop panicked on the index. ESP-Hosted sets the pin up afresh.
        if let Some(held) = self.c6_held.take() {
            std::mem::forget(held);
        }
        self.c6_enable = None;
        let started_at = Instant::now();
        let settings = self.settings.clone();
        let sysloop = self.sysloop.clone();
        let (reply, answer) = channels::channel();
        // The bring-up, as a closure: `move` hands it the modem, the event
        // loop and the settings, so it can run on another thread. Both the
        // modem and the running Wi-Fi are `Send`, which lets them cross.
        let work = move || {
            // A card that stalled the SDMMC host this boot leaves it unable
            // to move the C6's data, and esp_hosted answers that with an
            // assert: the C6 is then not started, and the board stays up on
            // USB (card.rs, `host_stalled`). Checked here, on the card's
            // thread, after the boot's mount has ended.
            let result = match card::host_stalled() {
                true => Err("the card stalled the SDMMC host the C6 shares; `card status` says more; \
                             reseat or change the card, then restart"
                    .to_string()),
                false => {
                    // From here on the C6's link may carry traffic, whatever
                    // becomes of the access point: `card mount` asks.
                    LINK_STARTED.store(true, Ordering::Release);
                    start_access_point(modem, sysloop, &settings)
                }
            };
            // What the stack of the thread that ran it kept free at worst,
            // in bytes: the card thread's margin, said in the event below.
            // SAFETY: a FreeRTOS query about the calling task (null).
            let margin = unsafe { sys::uxTaskGetStackHighWaterMark(core::ptr::null_mut()) };
            // The Wi-Fi's thread may have stopped listening: nothing to do then.
            let _ = reply.send((result, margin));
        };
        match self.card_jobs.as_ref() {
            Some(jobs) => {
                if !jobs.send(move |_card: &mut card::Card| work()) {
                    publish(|status| status.state = State::Failed);
                    lines::warning("wifi", "the Wi-Fi did not start: the card's thread, which starts it, has gone; USB only");
                    return;
                }
            }
            // No card thread: no card work can collide with the C6's start.
            None => work(),
        }
        // Waits while the card's thread finishes what was queued before, a
        // `card test` included.
        let (result, margin) = match answer.recv() {
            Ok(answer) => answer,
            Err(_) => {
                publish(|status| status.state = State::Failed);
                lines::warning("wifi", "the Wi-Fi did not start: its job never ran; USB only");
                return;
            }
        };
        // Whatever the bring-up answered, the tasks it started go below the
        // DShot line.
        let placed = set_hosted_priorities();
        let (running, mac, power) = match result {
            Ok(started) => started,
            Err(why) => {
                publish(|status| status.state = State::Failed);
                lines::warning("wifi", &format!("the Wi-Fi did not start ({why}): USB only"));
                return;
            }
        };
        keep_devid(&mac);
        let codes = make_codes(&running.name, &running.passphrase, &self.settings);
        if codes.is_none() {
            lines::warning("wifi", "the screen's codes could not be made: the settings are too long for a QR code");
        }
        if let Err(why) = web::start(self.settings.address) {
            lines::warning("wifi", &format!("the web server did not start ({why}): the access point runs without pages"));
        }
        // The telnet console beside the pages (telnet.rs).
        if let Err(why) = telnet::start() {
            lines::warning("wifi", &format!("the telnet console did not start ({why})"));
        }
        start_dns(self.settings.address);
        let name = running.name.clone();
        publish(|status| {
            status.state = State::Running;
            status.name = Some(name.clone());
            status.power_quarter_dbm = power;
            status.codes = codes;
        });
        let took_ms = started_at.elapsed().as_millis();
        // The internal RAM left with the Wi-Fi up: the Wi-Fi's buffers,
        // lwIP's and the server's all come from it; and the part of it the
        // DMA reaches, with its largest piece, which esp_hosted's buffers and
        // the card's need, and the report's (crate::report, `Memory`), said as
        // the report's event says it, to compare the two.
        let memory = report::memory_words(journal::memory_now());
        let power_text = match power {
            Some(quarters) => format!("{:.2} dBm ({} asked)", quarters as f32 / 4.0, self.settings.power_dbm),
            None => format!("an unknown power ({} dBm asked)", self.settings.power_dbm),
        };
        event(&format!(
            "access point {name} on channel {} at {power_text}, http://{}/, up in {took_ms} ms; \
             {placed} of esp_hosted's tasks below the DShot line; the card's thread kept {margin} bytes of its stack; \
             {memory}",
            self.settings.channel, self.settings.address
        ));
        self.running = Some(running);
        self.on = true;
    }

    /// `wifi off`: every browser closed, then the access point stopped, and
    /// the DNS responder with it. The C6 stays powered and its link up: a C6
    /// held in reset now would look to esp_hosted like a broken link, which
    /// it answers with a restart.
    fn stop(&mut self) {
        if !self.on {
            return;
        }
        let Some(running) = self.running.as_mut() else {
            // Never started this boot, or failed: there is nothing to stop.
            return;
        };
        web::close_all();
        match stop_and_wait(&mut running.wifi) {
            Ok(()) => {
                // Once the access point has stopped: one that did not stop
                // goes on answering names.
                dns::stop();
                publish(|status| status.state = State::Stopped);
                self.on = false;
                event("access point stopped: the stand is on USB alone until wifi on");
            }
            Err(error) => lines::warning("wifi", &format!("the access point did not stop ({error})")),
        }
    }
}

/// An `event` line of kind `wifi`.
fn event(text: &str) {
    lines::say!("event time_us={} kind=wifi text={text}", lines::now_us());
}

/// **The captive portal's DNS responder started** on the access point's
/// address (dns.rs), once the access point runs; a failure is said, and the
/// access point runs on, its home page opened by the screen's page code or
/// the address.
fn start_dns(address: Ipv4Addr) {
    if let Err(why) = dns::start(address) {
        lines::warning(
            "wifi",
            &format!("the DNS responder did not start ({why}): a phone opens the home page by its code or the address"),
        );
    }
}

// --- the access point ------------------------------------------------------------------

// ESP-Hosted's own start, which esp-idf-sys makes no binding for: two
// functions of its esp_hosted.h, `int esp_hosted_init(void)` and
// `int esp_hosted_connect_to_slave(void)`, each 0 on success. An `extern`
// block declares C functions the linker finds; calling one is `unsafe`,
// as Rust cannot check what it does.
extern "C" {
    fn esp_hosted_init() -> i32;
    fn esp_hosted_connect_to_slave() -> i32;
}

/// **Bring the C6 up and start the access point**, on the card's thread.
/// Answers the running Wi-Fi, the access point's MAC and the power read
/// back, or why it failed.
///
/// Every step after the driver exists leaks what was made on its way out,
/// rather than drop it (the module's notes).
fn start_access_point(
    modem: Modem<'static>,
    sysloop: EspSystemEventLoop,
    settings: &Settings,
) -> Result<(Running, [u8; 6], Option<i8>), String> {
    // ESP-Hosted started: it resets the C6 on GPIO54, starts SDIO slot 1's
    // card and waits for the C6's transport. Both calls answer 0 at once
    // when it has already started, as on a second `wifi on`.
    // SAFETY: two calls of ESP-Hosted's C API with no arguments, on the
    // card's thread, which is the only one that starts it.
    let started = unsafe { esp_hosted_init() };
    if started != 0 {
        return Err(format!("ESP-Hosted did not start: {started}"));
    }
    // SAFETY: as above.
    let connected = unsafe { esp_hosted_connect_to_slave() };
    if connected != 0 {
        return Err(format!("the C6 did not come up over SDIO: {connected}"));
    }
    // esp_wifi_init through esp_wifi_remote: the C6's Wi-Fi started over
    // that link. `None`: no NVS for the Wi-Fi driver, so the C6 keeps no
    // Wi-Fi settings of its own; the stand's are in the P4's NVS.
    let driver = match WifiDriver::new(modem, sysloop.clone(), None) {
        Ok(driver) => driver,
        Err(error) => {
            // The P4's side of a shortage: what internal RAM has left, and the largest block a
            // DMA buffer could take (ESP-Hosted's SDIO buffers are DMA blocks of 15.5 KB).
            // SAFETY: two reads of the heap's counters.
            let (free_kb, largest_dma_kb) = unsafe {
                (
                    sys::heap_caps_get_free_size(sys::MALLOC_CAP_INTERNAL) / 1024,
                    sys::heap_caps_get_largest_free_block(sys::MALLOC_CAP_INTERNAL | sys::MALLOC_CAP_DMA) / 1024,
                )
            };
            return Err(format!(
                "the C6 did not answer: {error} (internal RAM {free_kb} KB free, its largest DMA block {largest_dma_kb} KB)"
            ));
        }
    };
    // The access point's MAC: a request to the C6, which needs only its
    // driver started, not a mode.
    let mac = match driver.get_mac(WifiDeviceId::Ap) {
        Ok(mac) => mac,
        Err(error) => {
            std::mem::forget(driver);
            return Err(format!("the C6 did not give its MAC: {error}"));
        }
    };
    let devid = devid_of(&mac);
    let name = match &settings.name {
        Some(name) => name.clone(),
        None => default_name(&devid),
    };
    let passphrase = settings.passphrase_for(&devid);
    // The access point's interface: the stand's address on a /24, its DHCP
    // server handing out the rest and naming the stand as the DNS server,
    // which the captive portal's responder answers (dns.rs). esp-idf-svc
    // takes the field-by-field defaults of ESP-IDF's own access point
    // interface for everything else (`..`).
    let configuration = NetifConfiguration {
        ip_configuration: Some(ipv4::Configuration::Router(RouterConfiguration {
            subnet: Subnet { gateway: settings.address, mask: Mask(24) },
            dhcp_enabled: true,
            dns: Some(settings.address),
            secondary_dns: None,
        })),
        ..NetifConfiguration::wifi_default_router()
    };
    let access_point_interface = match EspNetif::new_with_conf(&configuration) {
        Ok(interface) => interface,
        Err(error) => {
            std::mem::forget(driver);
            return Err(format!("the access point's interface was not made: {error}"));
        }
    };
    // EspWifi always carries a station interface; it is never started, as
    // the radio is never put in station mode.
    let station_interface = match EspNetif::new(NetifStack::Sta) {
        Ok(interface) => interface,
        Err(error) => {
            std::mem::forget(driver);
            std::mem::forget(access_point_interface);
            return Err(format!("the station interface was not made: {error}"));
        }
    };
    let wifi = match EspWifi::wrap_all(driver, station_interface, access_point_interface) {
        Ok(wifi) => wifi,
        Err(error) => return Err(format!("the interfaces were not attached: {error}")),
    };
    let mut wifi = match BlockingWifi::wrap(wifi, sysloop) {
        Ok(wifi) => wifi,
        Err(error) => return Err(format!("the Wi-Fi's events were not had: {error}")),
    };
    if let Err(error) = configure(&name, &passphrase, settings) {
        std::mem::forget(wifi);
        return Err(format!("the C6 did not take the access point's settings: {error}"));
    }
    if let Err(error) = start_and_wait(&mut wifi) {
        std::mem::forget(wifi);
        return Err(format!("the access point did not start: {error}"));
    }
    let power = set_power(settings.power_dbm);
    Ok((Running { wifi, name, passphrase }, mac, power))
}

/// **The access point's settings, every field written out**, then the radio
/// put in access point mode (never station mode) and given them: two
/// requests to the C6.
fn configure(name: &str, passphrase: &str, settings: &Settings) -> Result<(), EspError> {
    // `wifi_config_t` is a C union of the station's and the access point's
    // settings; bindgen's `Default` fills it with zeros, every field's "not
    // set", and only the access point's member is then written.
    let mut config = sys::wifi_config_t::default();
    // SAFETY: the union's `ap` member is plain data (bytes and numbers), so
    // writing it is sound whatever the union held; the driver reads it as
    // the access point's settings because `WIFI_IF_AP` says so below.
    unsafe {
        let access_point = &mut config.ap;
        // The name and the passphrase are ASCII, checked by Settings or made
        // from the DEVID, and fit: 32 and 63 bytes at most, in fields of 32
        // and 64.
        access_point.ssid[..name.len()].copy_from_slice(name.as_bytes());
        access_point.ssid_len = name.len() as u8;
        access_point.password[..passphrase.len()].copy_from_slice(passphrase.as_bytes());
        access_point.channel = settings.channel;
        access_point.authmode = sys::wifi_auth_mode_t_WIFI_AUTH_WPA2_PSK;
        // AES-CCMP alone: with 0, a C6 may offer TKIP beside it.
        access_point.pairwise_cipher = sys::wifi_cipher_type_t_WIFI_CIPHER_TYPE_CCMP;
        access_point.ssid_hidden = 0;
        access_point.max_connection = MAX_STATIONS;
        // ESP-IDF's documented defaults, written rather than left at zero.
        access_point.beacon_interval = 100;
        access_point.csa_count = 3;
        access_point.dtim_period = 1;
        // Protected management frames offered, not required: every phone joins.
        access_point.pmf_cfg.capable = true;
        access_point.pmf_cfg.required = false;
    }
    // SAFETY: plain driver calls, each a request to the C6; the
    // configuration lives on this stack across the call, which copies it.
    unsafe {
        esp!(sys::esp_wifi_set_mode(sys::wifi_mode_t_WIFI_MODE_AP))?;
        esp!(sys::esp_wifi_set_config(sys::wifi_interface_t_WIFI_IF_AP, &mut config))?;
    }
    // **20 MHz wide**, one channel's width: the C6 otherwise starts 40 MHz
    // wide, and on channel 9 that covers channel 6 as well. A refusal leaves
    // the C6's own width, and says so, rather than no network at all.
    // SAFETY: a plain driver call, a request to the C6.
    let narrowed = unsafe { esp!(sys::esp_wifi_set_bandwidth(sys::wifi_interface_t_WIFI_IF_AP, sys::wifi_bandwidth_t_WIFI_BW_HT20)) };
    if let Err(error) = narrowed {
        lines::warning("wifi", &format!("the access point was not set 20 MHz wide ({error}): it may cover the channels beside its own"));
    }
    Ok(())
}

/// Start the access point and wait, at most [`START_TIMEOUT`], for the C6
/// to say it runs: its `AP_START` event, which also starts the interface and
/// its DHCP server. esp-idf-svc's own `start` would wait for ever.
fn start_and_wait(wifi: &mut BlockingWifi<EspWifi<'static>>) -> Result<(), EspError> {
    wifi.wifi_mut().start()?;
    // A shared borrow from here: the wait and its question both only read.
    let wifi: &BlockingWifi<EspWifi<'static>> = wifi;
    // The question is asked at each Wi-Fi event: "still not started?"
    wifi.wifi_wait_while(
        || match wifi.is_started() {
            Ok(started) => Ok(!started),
            Err(error) => Err(error),
        },
        Some(START_TIMEOUT),
    )
}

/// Stop the access point and wait for the C6 to say it stopped.
fn stop_and_wait(wifi: &mut BlockingWifi<EspWifi<'static>>) -> Result<(), EspError> {
    wifi.wifi_mut().stop()?;
    let wifi: &BlockingWifi<EspWifi<'static>> = wifi;
    wifi.wifi_wait_while(|| wifi.is_started(), Some(STOP_TIMEOUT))
}

/// **Set the transmit power**, which the driver takes only once started, in
/// quarter dBm, and read back what it kept: the C6 rounds to the steps it
/// has (8 dBm may come back as 7). `None`, with a warning, when it refused:
/// the access point then runs at the driver's default power.
fn set_power(power_dbm: u8) -> Option<i8> {
    let quarters = (power_dbm * 4) as i8;
    let mut kept: i8 = 0;
    // SAFETY: plain driver calls, each a request to the C6; `kept` is an
    // out-parameter on this stack.
    let result = unsafe {
        match esp!(sys::esp_wifi_set_max_tx_power(quarters)) {
            Ok(()) => esp!(sys::esp_wifi_get_max_tx_power(&mut kept)),
            Err(error) => Err(error),
        }
    };
    match result {
        Ok(()) => Some(kept),
        Err(error) => {
            lines::warning("wifi", &format!("the power was not set ({error}): the C6's default is in use"));
            None
        }
    }
}

/// A network a scan heard: its primary channel, its second channel's side
/// when it is 40 MHz wide, and its strongest signal.
struct Heard {
    bssid: [u8; 6],
    primary: u8,
    /// +4 or -4 channels for a 40 MHz network, 0 for 20 MHz.
    second_offset: i8,
    rssi_dbm: i8,
}

/// **Listen on each channel in turn**, passively, the station side switched
/// on for the scan alone and the access point's mode put back after, whatever
/// happened: the stand never joins a network (protocol.md, "Transport").
/// Each network once, by its BSSID, at its strongest.
fn listen(from: u8, to: u8, duration_ms: u32) -> Result<Vec<Heard>, String> {
    let channels = (to - from + 1) as u32;
    let per_channel_ms = (duration_ms / channels).clamp(100, LONGEST_LISTEN_MS);
    // SAFETY: plain driver calls, each a request to the C6.
    if let Err(error) = unsafe { esp!(sys::esp_wifi_set_mode(sys::wifi_mode_t_WIFI_MODE_APSTA)) } {
        return Err(format!("the radio did not take the scan's mode: {error}"));
    }
    let mut heard: Vec<Heard> = Vec::new();
    let mut failure = None;
    for channel in from..=to {
        // The config is plain data; bindgen's `Default` gives every field
        // its "none" before the ones that matter are written.
        let mut config = sys::wifi_scan_config_t::default();
        config.channel = channel;
        config.show_hidden = true;
        config.scan_type = sys::wifi_scan_type_t_WIFI_SCAN_TYPE_PASSIVE;
        config.scan_time.passive = per_channel_ms;
        config.home_chan_dwell_time = HOME_CHANNEL_MS;
        // SAFETY: the configuration lives on this stack across the call,
        // which blocks until the channel has been listened to.
        if let Err(error) = unsafe { esp!(sys::esp_wifi_scan_start(&config, true)) } {
            failure = Some(format!("channel {channel}: {error}"));
            break;
        }
        let mut count: u16 = 0;
        // SAFETY: an out-parameter on this stack.
        unsafe { sys::esp_wifi_scan_get_ap_num(&mut count) };
        let mut records = vec![sys::wifi_ap_record_t::default(); count as usize];
        // SAFETY: room for `count` records, and `count` says how many were
        // written back.
        unsafe { sys::esp_wifi_scan_get_ap_records(&mut count, records.as_mut_ptr()) };
        for record in records.iter().take(count as usize) {
            let second_offset = match record.second {
                sys::wifi_second_chan_t_WIFI_SECOND_CHAN_ABOVE => 4,
                sys::wifi_second_chan_t_WIFI_SECOND_CHAN_BELOW => -4,
                _ => 0,
            };
            // The same network heard from a neighbouring channel too: kept
            // once, at its strongest.
            match heard.iter_mut().find(|known| known.bssid == record.bssid) {
                Some(known) => known.rssi_dbm = known.rssi_dbm.max(record.rssi),
                None => heard.push(Heard { bssid: record.bssid, primary: record.primary, second_offset, rssi_dbm: record.rssi }),
            }
        }
    }
    // SAFETY: as above; the access point alone again.
    let restored = unsafe { esp!(sys::esp_wifi_set_mode(sys::wifi_mode_t_WIFI_MODE_AP)) };
    if let Err(error) = restored {
        lines::warning("wifi", &format!("the radio did not go back to the access point's mode alone ({error})"));
    }
    match failure {
        Some(why) => Err(why),
        None => Ok(heard),
    }
}

/// **How much of a network's power falls in a channel**, as a factor: 20
/// MHz channels are 5 MHz apart, and a network's signal falls off away from
/// its centre as the OFDM spectral mask allows, about 2, 6, 20 and 28 dB at
/// 1 to 4 channels; nothing counts beyond. A 40 MHz network covers its
/// second channel as well.
fn overlap(channel: u8, network: &Heard) -> f32 {
    const FALL_DB: [f32; 5] = [0.0, 2.0, 6.0, 20.0, 28.0];
    let mut centres = vec![network.primary as i32];
    if network.second_offset != 0 {
        centres.push(network.primary as i32 + network.second_offset as i32);
    }
    let mut most: f32 = 0.0;
    for centre in centres {
        let apart = (channel as i32 - centre).unsigned_abs() as usize;
        // `get` answers `None` past the table's end: nothing counts there.
        if let Some(fall) = FALL_DB.get(apart) {
            most = most.max(10f32.powf(-fall / 10.0));
        }
    }
    most
}

/// The scan's answer: an `item channel` line for each channel listened to,
/// then `ok wifi scan` with the quietest, the load being every network's
/// power, in mW, weighed by how much of the channel it takes, said in dBm.
fn report(heard: &[Heard], from: u8, to: u8, current: u8, took: Duration) {
    let mut quietest: Option<(u8, f32)> = None;
    for channel in from..=to {
        let on_it: Vec<&Heard> = heard.iter().filter(|network| network.primary == channel).collect();
        let strongest = on_it.iter().map(|network| network.rssi_dbm).max();
        let mut load_mw: f32 = 0.0;
        for network in heard {
            load_mw += overlap(channel, network) * 10f32.powf(network.rssi_dbm as f32 / 10.0);
        }
        let load_text = match load_mw > 0.0 {
            true => format!("{:.1}", 10.0 * load_mw.log10()),
            false => "-".to_string(),
        };
        let strongest_text = match strongest {
            Some(rssi) => rssi.to_string(),
            None => "-".to_string(),
        };
        lines::say!("item channel channel={channel} networks={} strongest_dbm={strongest_text} load_dbm={load_text}", on_it.len());
        quietest = match quietest {
            Some((_, best)) if best <= load_mw => quietest,
            _ => Some((channel, load_mw)),
        };
    }
    let quietest_text = match quietest {
        Some((channel, _)) => channel.to_string(),
        None => "-".to_string(),
    };
    lines::ok(
        "wifi",
        &format!("scan quietest={quietest_text} current={current} networks={} duration_ms={}", heard.len(), took.as_millis()),
    );
}

/// **Set esp_hosted's tasks to [`HOSTED_PRIORITY`]**, level with lwIP's on
/// core 0; answers how many were found. They are found by name, as
/// esp_hosted keeps their handles to itself.
fn set_hosted_priorities() -> usize {
    let mut placed = 0;
    for name in HOSTED_TASKS {
        // SAFETY: a FreeRTOS lookup by a NUL-terminated name; null when no
        // task has it.
        let task = unsafe { sys::xTaskGetHandle(name.as_ptr()) };
        if task.is_null() {
            continue;
        }
        // SAFETY: the handle of a task that exists, and esp_hosted never
        // deletes these.
        unsafe { sys::vTaskPrioritySet(task, HOSTED_PRIORITY) };
        placed += 1;
    }
    placed
}

/// **The screen's codes**, from the name and the passphrase in use and this
/// boot's settings: `None` when either text needs a QR code past version 10.
fn make_codes(name: &str, passphrase: &str, settings: &Settings) -> Option<Arc<JoinCodes>> {
    let address = format!("http://{}/", settings.address);
    let join = QrGrid::encode(&screen::join_text(name, passphrase), LARGEST_CODE_VERSION)?;
    let page = QrGrid::encode(&address, LARGEST_CODE_VERSION)?;
    Some(Arc::new(JoinCodes { join, page, network: name.to_string(), address }))
}
