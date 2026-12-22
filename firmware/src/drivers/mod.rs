//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The parts' drivers: each file speaks to one part and knows nothing of the
//! stand's rules, which live above them.
//!
//! **Every driver has a `probe`**: a self-test that answers
//! `None` when the part is well and a sentence saying what is wrong when it is
//! not. The console's `probe` command prints only the sentences, so a stand
//! whose parts are all well answers with nothing but its `ok`.

pub mod aht20;
pub mod aht20_frame;
pub mod bmp280;
pub mod bmp280_search;
pub mod bus;
pub mod card;
pub mod crc8;
pub mod dma_memory;
pub mod dshot;
pub mod dshot_reply;
pub mod esc_telemetry;
pub mod esc_telemetry_packet;
pub mod fatfs_scratch;
pub mod hx711;
pub mod ili9341;
pub mod ina226;
pub mod microphone;
pub mod microphone_verdict;
pub mod qmi8658;
pub mod qmi8658_health;
pub mod sdp810;
pub mod sht45;
pub mod tower_bus;
