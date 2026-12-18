//! BDLMiner V3 ESP32 firmware library.
//!
//! This crate provides hardware-specific utilities for the ESP32 boards,
//! including PSRAM detection and board features.

pub mod ota;
pub mod system;
pub mod wifi;
pub use ota::supported as ota_supported;
pub use system::has_psram;

#[cfg(feature = "m5stickc-plus2")]
pub mod m5stickc;

#[cfg(feature = "display")]
pub mod periph;
