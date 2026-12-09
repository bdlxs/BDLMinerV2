//! BDLMiner V3 ESP32 firmware library.
//!
//! This crate provides hardware-specific utilities for the ESP32 boards,
//! including PSRAM detection and board features.

mod system;
pub mod ota;
mod wifi;
pub use system::has_psram;
pub use ota::supported as ota_supported;
