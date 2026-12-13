//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The firmware's version from garden's buildstamp, then the ESP-IDF link
//! arguments that esp-idf-sys computed, handed on to this binary.
fn main() {
    buildstamp::stamp();
    embuild::espidf::sysenv::output();
}
