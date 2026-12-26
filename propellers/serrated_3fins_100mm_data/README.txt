propeller_prober experiment 2026-12-26_1127_serrated_3fins_100mm, format version 1

This folder is one experiment of the propeller_prober test stand: a propeller, or the motor alone in
a baseline, measured at each point of its sweeps. Every file is in an open format any tool reads
offline: uncompressed PCM WAV; CSV, JSON and text in plain ASCII, C locale (a point for decimals, no
thousands separators), LF line ends. Times are microseconds since the board's boot, which
config.json's clock dates: the board's microsecond set_time_us was the wall time unix_ms, in
milliseconds since 1970 UTC, utc_offset_min minutes east of UTC. An experiment resumed after a reset
goes on in a new boot, which an entry of config.json's resumptions dates the same way, from the
sweep and attempt it names on: a row belongs to the last resumption at or before its sweep and
attempt, the silence counting as sweep 0, attempt 0, and the silence after as the sweep after the
last, attempt 0. doc/protocol.md in the propeller_prober repository specifies every file.

Files
  README.txt     this file
  config.json    the device's keys with the values the experiment ran with, then its own: its id,
                 kind, state, clock, resumptions, supply, propeller, sweep, vibration, progress,
                 stops and the sensors found at its start
  telemetry.csv  every telemetry line
  points.csv     one row per dwell, per zero and for each silence: the board's means and levels
  index.csv      one row per recorded file, added once the file is whole
  events.csv     commands with their clients, replies, stops, warnings, events and notes
  health.csv     the board's health once a second: its load, its free memory and the chip's
                 temperature
  audio/         one WAV file per dwell and microphone, and each silence's
  vibration/     one WAV file per dwell, and each silence's; none without the vibration sensor
  results.json   the report's numbers: written when the experiment ends, and again by the console's
                 report id=<id>

Recordings
A dwell's audio file is audio/sweep<n>_<leg>_<nn>_<position>.wav: the sweep from 1, its leg, up or
down, the point's place in the leg from 01, and the microphone, top, plane or bottom, such as
audio/sweep2_down_07_plane.wav. A sweep run again after a stop keeps the stopped attempt's files and
names its k-th retry's with _retry<k> after the sweep, such as
audio/sweep2_retry1_down_07_plane.wav. The silence's is audio/silence_<position>.wav, such as
audio/silence_bottom.wav, and the silence after's, recorded once the last sweep is done,
audio/silence_after_<position>.wav, such as audio/silence_after_bottom.wav. The vibration sensor's
files are named as the audio's without the position: vibration/sweep2_down_07.wav,
vibration/silence.wav, vibration/silence_after.wav.

Audio: mono, 24-bit PCM at 48000 samples a second, after a header of exactly 512 bytes, its fmt
chunk then a padding chunk, so that the samples start on a sector.

Vibration: 4 channels of 16-bit PCM, x, y and z in the stand's axes, which config.json's
stand.vibration_axes gives, at config.json's vibration_scale counts per g, then the sample counter's
low 16 bits, so that each file shows its own gaps; after a 512-byte header like the audio's whose
rate is the window's measured rate rounded to 1 Hz, which points.csv's vibration_rate_hz has exact.

CSV files
A header row whose names carry their units, commas between cells, an empty cell for no value, a cell
in double quotes when it holds a comma, a quote or a line end, each quote in it doubled (RFC 4180).

telemetry.csv: every telemetry line, its keys the header in the line's order, a value the line
prints as - an empty cell.
  sequence           counted every line, shown or not: a gap is a dropped line
  time_us            when the line closed
  state              the motor's state: idle, arming, armed, run or stopped
  target_rpm         the speed loop's target, in RPM, whole; empty while the loop is off
  set_point_rpm      the target through the ramps, in RPM, whole; 0 while the motor spins up from
                     rest
  throttle           the throttle, in DShot steps from 0 to 1999
  good_replies       the ESC's good replies in the line's period
  bad_replies        its failed replies in the period
  electrical_rpm     the mean electrical RPM of the good replies that carry a speed: the shaft's RPM
                     times config.json's pole_pairs
  cell_time_us       when the HX711's sample was ready; each sample is in one line only
  cell_raw           the sample, the HX711's 24-bit count
  ina226_time_us     when the INA226's result was ready
  ina226_bus_raw     its bus voltage register, the supply's voltage: 1.25 mV a step
  ina226_shunt_raw   its shunt voltage register, signed, 2.5 microvolts a step: the current times
                     shunt_milliohm
  esc_time_us        when the ESC's telemetry packet arrived
  esc_temperature_c  its temperature, in degrees Celsius
  esc_voltage_mv     always empty: the ESC's own voltage is not a measurement; the INA226's is
  esc_current_ma     always empty: the ESC's own current is not a measurement; the INA226's is
  wake_pa            the SDP810's mean over the line's period, before its zero line, in Pa
  vibration_mg       the three axes' combined RMS over the period, each less its mean, in mg
  recording          the recording in progress, counted from 1, the silence the first, the silence
                     after the last; empty outside one
  flags              the line's flags, separated by commas: the cell in double quotes when there are
                     two or more

points.csv: one row per dwell, per zero and for each silence, as each window ends; every mean over
its window, reckoned from the last zero before it.
  sweep                        the sweep, from 1; empty for the silences
  attempt                      the sweep's attempt, from 1: a sweep run again after a stop is the
                               next
  leg                          up or down; empty for a zero and the silences
  index                        the point's place in its leg, from 1
  kind                         dwell, silence, zero_before, zero_turn, zero_after or silence_after
  target_rpm                   the point's target, in RPM
  start_us                     when the window opened
  end_us                       when it closed: a moment counts from start_us up to, and not at,
                               end_us
  samples                      the HX711's samples in the window
  flags                        separated by semicolons: unsettled, aborted, throttle_limited,
                               in_range, near_power, zero_drift, card_error, room_changed on the
                               silence after's row when the two silences are more than 3 dB apart at
                               a microphone, and dry_run on every row of a dry run
  thrust_g                     thrust from the last zero, in g, to six significant digits
  cell_mean                    the HX711's mean count, to 0.1 count
  cell_deviation               its standard deviation, in counts
  rpm                          the mean speed, weighted by the ESC's good replies, in RPM; the
                               simulated motor's in a dry run
  supply_v                     the mean supply voltage, in V
  current_a                    the mean current, in A
  power_w                      the mean of the voltage times the current, in W
  power_less_idle_w            the same less the voltage times the last zero's idle current, in W
  sound_top_dba                the top microphone's A-weighted level less its offset, in dB, to
                               0.001
  sound_plane_dba              the plane microphone's
  sound_bottom_dba             the bottom microphone's
  wake_pa                      the wake's pressure less the last zero's, in Pa, to 0.001; for a zero
                               and the silences, the mean as read
  wake_deviation_pa            the standard deviation of the lines' wake_pa in the window, in Pa
  vibration_x_mg               the x axis's RMS less its mean, in the stand's axes, in mg, to 0.001
  vibration_y_mg               the y axis's
  vibration_z_mg               the z axis's
  vibration_rate_hz            the vibration sensor's measured rate, in Hz, to 0.001
  vibration_lost               the vibration samples lost in the window, 0 expected
  room_pressure_pa             the room's pressure, the mean of once-a-second reads, in Pa, to 0.1
  room_temperature_c           the room's temperature, the SHT45's plus config.json's
                               calibration.room_temperature_offset_c, or while the SHT45 gave
                               nothing the BMP280's plus calibration.bmp280_temperature_offset_c, in
                               degrees Celsius, to 0.01
  room_humidity_percent        the room's relative humidity, the SHT45's at the room's temperature,
                               in percent, to 0.01
  esc_temperature_c            the ESC's temperature, the mean of its packets, in degrees Celsius,
                               to 0.1
  watch_thrust                 the thrust rule's largest excursion at the point, signed, as a share
                               of its band: 1 is the band's edge, where the rule fires
  watch_power                  the power rule's
  watch_sound                  the sound rule's
  watch_speed                  the speed rule's
  sht45_temperature_c          the SHT45's own temperature, before the offset, the mean of
                               once-a-second reads, in degrees Celsius, to 0.01; empty without the
                               SHT45
  sht45_humidity_percent       the SHT45's own relative humidity, at its own temperature, in
                               percent, to 0.01
  bmp280_temperature_c         the BMP280's own temperature, its die's, the mean of once-a-second
                               reads, in degrees Celsius, to 0.01; empty without the BMP280
  aht20_temperature_c          the AHT20's temperature, the mean of its measurements, one every 2 s,
                               in degrees Celsius, to 0.01; empty without a reading in the window
                               that its self-test passed; never the room's
  aht20_humidity_percent       the AHT20's relative humidity, in percent, to 0.01
  sht45_room_temperature_c     the SHT45's temperature made the room's, its own plus config.json's
                               calibration.room_temperature_offset_c, the mean of once-a-second
                               reads, in degrees Celsius, to 0.01; empty without the SHT45
  sht45_room_humidity_percent  the SHT45's relative humidity moved to that temperature, in percent,
                               to 0.01
  bmp280_room_temperature_c    the BMP280's temperature made the room's, its own plus
                               calibration.bmp280_temperature_offset_c, in degrees Celsius, to 0.01;
                               empty without the BMP280
  aht20_room_temperature_c     the AHT20's temperature made the room's, its own plus
                               calibration.aht20_temperature_offset_c, in degrees Celsius, to 0.01;
                               never the room's
  aht20_room_humidity_percent  the AHT20's relative humidity moved to that temperature, in percent,
                               to 0.01
  watch_vibration              the vibration rule's, read as watch_thrust's: its highest axis

index.csv: one row per recorded file, once the file is whole.
  file        the file's path in this folder
  sweep       the sweep, from 1; empty for the silences
  attempt     the sweep's attempt, from 1
  leg         up or down; empty for the silences
  point       the point's place in its leg, from 1
  microphone  top, plane or bottom; vibration for the vibration sensor's file
  target_rpm  the point's target, in RPM
  rpm         the window's mean speed, in RPM
  start_us    when the window opened
  end_us      when it closed

events.csv: one row per command a client sent and per line the board sent, but the telemetry,
status, item, check, file_data, file_end, average, recorded, saved and dwell lines, whose content
the other files hold, and the heartbeat command.
  time_us  the line's own time_us when it has one, else when it was sent
  client   the client that sent the command or got the reply, such as usb or browser1; empty for the
           board's own lines
  kind     command, reply, boot, stop, warning, event, note, clock, client or card
  text     the line as it was, any passphrase hidden

health.csv: one row a second from Start to the run's last rows, the board's health; the status line
ends with the same values, under the same names.
  time_us           when the values were read: the moment the main loop's core's idle task's counter
                    was read
  cpu_percent       the busier core's load, the greater of cpu0_percent and cpu1_percent, in
                    percent, to 0.1; empty when either is
  internal_free_kb  the internal RAM free, in KB of 1,024 bytes
  internal_min_kb   the least internal RAM free since boot, or since the last memory command=reset
                    before the run, each internal heap's own low-water mark summed, which can be
                    less than was ever free at one moment, in KB
  psram_free_kb     the PSRAM free, in KB; empty without PSRAM
  chip_c            the chip's own temperature sensor, in degrees Celsius, in the driver's
                    whole-degree steps less its calibration's tenths, printed to 0.1; empty without
                    the sensor
  cpu0_percent      the share of the time since the reading before, a second, that core 0, the
                    system's, or core 1, the measurement's, did not spend in its FreeRTOS idle task,
                    in percent, to 0.1; empty in the first second after boot, and for a second whose
                    two readings disagree
  cpu1_percent      the share of the time since the reading before, a second, that core 0, the
                    system's, or core 1, the measurement's, did not spend in its FreeRTOS idle task,
                    in percent, to 0.1; empty in the first second after boot, and for a second whose
                    two readings disagree

