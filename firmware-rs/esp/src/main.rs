//! BDLMiner V3 for ESP32 boards, in Rust on ESP-IDF.
//!
//! Boot: settings from NVS, WiFi (saved network, fallbacks, else the setup
//! portal), SNTP, the hardware SHA miner on the last core and a software
//! miner on the others, the pool task, the dashboard, then the once-a-second
//! supervision loop.
// global_asm! of the Xtensa kernels (src/hwsha.rs).
#![cfg_attr(target_arch = "xtensa", feature(asm_experimental_arch))]

#[cfg(any(feature = "gamma601", feature = "nerdnos"))]
mod asic;
#[cfg(feature = "display")]
mod beeper;
mod captive;
mod crash;
#[cfg(feature = "display")]
mod display;
#[cfg(feature = "gamma601")]
mod gamma601;
mod http;
mod hwsha;
#[cfg(all(feature = "display", not(feature = "m5stack")))]
mod lcd;
#[cfg(feature = "m5stickc-plus2")]
use bdlminer_esp::m5stickc;
#[cfg(feature = "nerdnos")]
mod nerdnos;
mod nvs;
#[cfg(any(feature = "gamma601", feature = "nerdnos", feature = "display"))]
use bdlminer_esp::periph;
mod portal;
use bdlminer_esp::system;
use bdlminer_esp::wifi;

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use bdlminer_app::app::{App, Platform};
#[cfg(not(any(feature = "gamma601", feature = "nerdnos")))]
use bdlminer_app::miner::{run_worker, WorkerOptions};
use bdlminer_app::notify::{BodySink, HttpClient};
use bdlminer_app::platform::{BoardKind, BoardProfile, Clock, Storage, SystemInfo};
use bdlminer_app::pool;
use bdlminer_app::std_platform::TcpNetwork;
use bdlminer_esp::ota;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::cpu::Core;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::task::thread::ThreadSpawnConfiguration;
use esp_idf_svc::http::client::{Configuration as HttpConfiguration, EspHttpConnection};
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::sntp::EspSntp;
use esp_idf_svc::wifi::{BlockingWifi, Configuration as Wifi};

use crate::system::{EspClock, EspSystem};

/// The board's name and C++ firmware environment (with "-rust"), as the
/// dashboard and the update channel know them.
fn board_identity() -> (&'static str, &'static str) {
    // The environment with a NUL: GitHub updates require "<env>\0" in the
    // downloaded image (the C++ firmware's board marker). Only this board's
    // string is compiled in, so an image never names another board.
    #[cfg(feature = "gamma601")]
    const ID: (&str, &str) = ("Bitaxe-Gamma-601", "bitaxe-gamma-601-rust\0");
    #[cfg(feature = "nerdnos")]
    const ID: (&str, &str) = ("NerdNOS", "nerdnos-rust\0");
    #[cfg(feature = "m5stickc-plus2")]
    const ID: (&str, &str) = ("M5StickC Plus2", "m5stickc-plus2-rust\0");
    #[cfg(all(feature = "m5stack", esp32s3))]
    const ID: (&str, &str) = ("M5Stack-S3", "m5stack-s3-rust\0");
    #[cfg(all(feature = "m5stack", not(esp32s3)))]
    const ID: (&str, &str) = ("M5Stack-ESP32", "m5stack-esp32-rust\0");
    #[cfg(feature = "lilygo-t-display-s3")]
    const ID: (&str, &str) = ("T-Display-S3", "lilygo-t-display-s3-rust\0");
    #[cfg(feature = "lilygo-t-display")]
    const ID: (&str, &str) = ("T-Display", "lilygo-t-display-rust\0");
    #[cfg(feature = "cyd-st7789")]
    const ID: (&str, &str) = ("CYD-2432S028R-ST7789", "esp32-2432s028r-st7789-rust\0");
    #[cfg(all(feature = "cyd", not(feature = "cyd-st7789")))]
    const ID: (&str, &str) = ("CYD-2432S028R", "esp32-2432s028r-rust\0");
    #[cfg(not(any(
        feature = "gamma601",
        feature = "nerdnos",
        feature = "m5stickc-plus2",
        feature = "m5stack",
        feature = "lilygo-t-display-s3",
        feature = "lilygo-t-display",
        feature = "cyd"
    )))]
    const ID: (&str, &str) = if cfg!(esp32s3) {
        ("ESP32-S3", "esp32s3-rust\0")
    } else if cfg!(esp32s2) {
        ("ESP32-S2", "esp32s2-rust\0")
    } else if cfg!(esp32c3) {
        ("ESP32-C3", "esp32c3-rust\0")
    } else {
        ("ESP32", "esp32-rust\0")
    };
    let env: &'static str = std::hint::black_box(ID.1);
    (ID.0, env.trim_end_matches('\0'))
}

fn board_profile() -> BoardProfile {
    let (name, env) = board_identity();
    BoardProfile {
        name,
        env,
        kind: if cfg!(feature = "gamma601") {
            BoardKind::Gamma601
        } else if cfg!(feature = "nerdnos") {
            BoardKind::NerdNos
        } else {
            BoardKind::Esp32
        },
        m5: cfg!(feature = "m5"),
        // The screen pages the settings may choose from, as the C++ firmware
        // reports them.
        // The Gamma's 128x32 OLED has its own summary, no pages.
        display_pages: if cfg!(all(feature = "display", not(feature = "gamma601"))) {
            bdlminer_app::screen::PAGES as u8
        } else {
            0
        },
        temperature_sensor: cfg!(any(esp32s2, esp32s3, esp32c3, feature = "m5stickc-plus2")),
    }
}

/// Opens a connection (TCP, TLS handshake, request headers: one call of
/// esp_http_client) and counts it in the diagnostics' TLS profile.
fn timed_connect<E: std::fmt::Display>(connect: impl FnOnce() -> Result<(), E>) -> Result<(), String> {
    let start = std::time::Instant::now();
    let result = connect();
    let elapsed = start.elapsed().as_millis().min(u32::MAX as u128) as u32;
    bdlminer_app::runtime::tls_handshake(result.is_ok(), elapsed);
    result.map_err(|e| e.to_string())
}

/// Notifications over HTTPS, verified with ESP-IDF's certificate bundle.
struct EspHttp;

impl HttpClient for EspHttp {
    fn post(&self, url: &str, headers: &[(&str, &str)], body: &[u8]) -> Result<u16, String> {
        // TLS hashes with the SHA peripheral too: keep the miner off it.
        let _hold = hwsha::Hold::new();
        let config = HttpConfiguration {
            timeout: Some(Duration::from_secs(15)),
            crt_bundle_attach: Some(esp_idf_svc::sys::esp_crt_bundle_attach),
            ..Default::default()
        };
        let mut conn = EspHttpConnection::new(&config).map_err(|e| e.to_string())?;
        let length = body.len().to_string();
        let mut all: Vec<(&str, &str)> = headers.to_vec();
        all.push(("Content-Length", &length));
        timed_connect(|| conn.initiate_request(esp_idf_svc::http::Method::Post, url, &all))?;
        conn.write_all(body).map_err(|e| e.to_string())?;
        conn.initiate_response().map_err(|e| e.to_string())?;
        Ok(conn.status())
    }

    /// GitHub sends release files to another host with a link that is only
    /// valid for a few minutes (refused with the non-standard 618, or 403,
    /// 404, 410): a refused link is not retried as is, the whole chain is
    /// asked again for a fresh one.
    fn get(&self, url: &str, headers: &[(&str, &str)], sink: &mut dyn BodySink) -> Result<u16, String> {
        let _hold = hwsha::Hold::new();
        let config = HttpConfiguration {
            timeout: Some(Duration::from_secs(20)),
            // GitHub's redirect links (signed tokens) exceed the default 512 bytes.
            buffer_size: Some(4096),
            buffer_size_tx: Some(1024),
            crt_bundle_attach: Some(esp_idf_svc::sys::esp_crt_bundle_attach),
            ..Default::default()
        };
        for attempt in 1..=3 {
            let mut url = url.to_owned();
            let mut redirected = false;
            let mut hops = 0;
            loop {
                hops += 1;
                if hops > 5 {
                    return Err("too many redirects".into());
                }
                // Plain HTTP only for a first address given as such (a pool's
                // statistics on the local network); never after a redirect.
                if !url.starts_with("https://") && (redirected || !url.starts_with("http://")) {
                    return Err("refused a non-HTTPS link".into());
                }
                let mut conn = EspHttpConnection::new(&config).map_err(|e| e.to_string())?;
                timed_connect(|| conn.initiate_request(esp_idf_svc::http::Method::Get, &url, headers))?;
                conn.initiate_response().map_err(|e| e.to_string())?;
                let status = conn.status();
                if (300..400).contains(&status) {
                    if let Some(location) = conn.header("Location") {
                        url = location.to_owned();
                        redirected = true;
                        continue;
                    }
                }
                if status == 200 {
                    let length = conn.header("Content-Length").and_then(|l| l.trim().parse::<u64>().ok());
                    sink.begin(length)?;
                    let mut buf = [0u8; 2048];
                    loop {
                        let n = conn.read(&mut buf).map_err(|e| e.to_string())?;
                        if n == 0 {
                            break;
                        }
                        sink.data(&buf[..n])?;
                    }
                    return Ok(200);
                }
                let refused = redirected && matches!(status, 618 | 403 | 404 | 410);
                if !refused || attempt == 3 {
                    return Ok(status);
                }
                log::warn!("download link refused (HTTP {status}); asking GitHub for a fresh one");
                thread::sleep(Duration::from_secs(2));
                break;
            }
        }
        Err("download link refused".into())
    }
}

/// Some networks block NTP. Certificates are checked against the clock, so
/// no HTTPS request could ever be made: after a minute without NTP, the
/// pool's job time (within minutes of the real time) sets it; NTP corrects
/// it whenever it answers. A time before this firmware was built is never
/// the real one (an expired certificate would pass as valid): refused.
fn clock_from_pool(app: &App) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static DONE: AtomicBool = AtomicBool::new(false);
    static REFUSED: AtomicBool = AtomicBool::new(false);
    if DONE.load(Ordering::Relaxed) || app.clock.unix_time().is_some() || app.clock.millis() < 60_000 {
        return;
    }
    let oldest = bdlminer_core::build_time::oldest_plausible(env!("BDL_BUILD_DATE"), 1_700_000_000);
    let job = app.miner.job_time();
    if job < oldest {
        if job != 0 && !REFUSED.swap(true, Ordering::Relaxed) {
            app.log("[time] the pool's job time is older than this firmware: not used to set the clock");
        }
        return;
    }
    let now = esp_idf_svc::sys::timeval { tv_sec: job as _, tv_usec: 0 };
    if unsafe { esp_idf_svc::sys::settimeofday(&now, std::ptr::null()) } == 0 {
        DONE.store(true, Ordering::Relaxed);
        app.log("[time] NTP not answering: clock set from the pool's job time");
    }
}

/// V17.0 diagnostics: which cores run a Scrypt worker, chosen when building
/// with BDL_SCRYPT_CORES: "1" (Core 1 only), "0" (Core 0 only), or unset /
/// "dual" (both, the normal firmware). Any other value fails the build.
#[cfg(not(any(feature = "gamma601", feature = "nerdnos")))]
const SCRYPT_CORES_MODE: u8 = {
    match option_env!("BDL_SCRYPT_CORES") {
        None => 2,
        Some(value) => match value.as_bytes() {
            b"1" => 1,
            b"0" => 0,
            b"dual" | b"" => 2,
            _ => panic!("BDL_SCRYPT_CORES must be 0, 1 or dual"),
        },
    }
};

/// V17.1 experiment: milliseconds the second Scrypt worker waits, after the
/// first job is available, before its first batch (BDL_SCRYPT_STAGGER_MS at
/// build time, 0 to 1000; unset = 0, the normal firmware). Both workers wait
/// for that job on the same 1 ms poll, so the offset is not lost in
/// `run_worker`'s 100 ms wait. Later reconnections are not staggered.
#[cfg(not(any(feature = "gamma601", feature = "nerdnos")))]
const SCRYPT_STAGGER_MS: u32 = {
    match option_env!("BDL_SCRYPT_STAGGER_MS") {
        None => 0,
        Some(value) => {
            let digits = value.as_bytes();
            assert!(!digits.is_empty() && digits.len() <= 4, "BDL_SCRYPT_STAGGER_MS: 0 to 1000");
            let mut ms = 0u32;
            let mut i = 0;
            while i < digits.len() {
                let d = digits[i];
                assert!(d.is_ascii_digit(), "BDL_SCRYPT_STAGGER_MS: digits only");
                ms = ms * 10 + (d - b'0') as u32;
                i += 1;
            }
            assert!(ms <= 1000, "BDL_SCRYPT_STAGGER_MS: 0 to 1000");
            ms
        }
    }
};

/// V17.3: lookup gap of the Scrypt work area in internal SRAM, per core,
/// chosen at build time: BDL_SCRYPT_SRAM_GAP_CORE1 / _CORE0 = 2, 4, 8 or 16
/// (one ROMix block in k kept: 64, 32, 16 or 8 KiB). Unset or "psram": the
/// full 128 KiB from the heap (PSRAM), the normal firmware. Stored as log2(k),
/// 0 for PSRAM.
#[cfg(not(any(feature = "gamma601", feature = "nerdnos")))]
const fn sram_gap_from_env(value: Option<&str>) -> u32 {
    match value {
        None => 0,
        Some(value) => match value.as_bytes() {
            b"" | b"psram" => 0,
            b"2" => 1,
            b"4" => 2,
            b"8" => 3,
            b"16" => 4,
            _ => panic!("BDL_SCRYPT_SRAM_GAP_CORE*: psram, 2, 4, 8 or 16"),
        },
    }
}

#[cfg(not(any(feature = "gamma601", feature = "nerdnos")))]
const SCRYPT_SRAM_GAP_CORE1: u32 = sram_gap_from_env(option_env!("BDL_SCRYPT_SRAM_GAP_CORE1"));
#[cfg(not(any(feature = "gamma601", feature = "nerdnos")))]
const SCRYPT_SRAM_GAP_CORE0: u32 = sram_gap_from_env(option_env!("BDL_SCRYPT_SRAM_GAP_CORE0"));

/// Internal RAM the firmware must still have free in operation once a
/// Scrypt work area is taken from it: WiFi's dynamic receive buffers alone
/// may take 32 x 1.6 KiB in a burst. V17.0 ran with ~103 KiB free.
#[cfg(not(any(feature = "gamma601", feature = "nerdnos")))]
const SRAM_MIN_OPERATING_FREE: usize = 64 * 1024;
/// Internal RAM the tasks started after the workers (pool, screen, web
/// server, mDNS...) took in V17.0: 183 KiB free before the workers, 103 KiB
/// once everything ran, two worker stacks included. Plus the HTTPS task
/// (notifications, statistics, updates: 14 KiB stack), paused in V17.0.
#[cfg(not(any(feature = "gamma601", feature = "nerdnos")))]
const SRAM_LATER_TASKS: usize = (56 + 14) * 1024;
/// One Scrypt worker's 12 KiB stack and task block (13 KiB measured).
#[cfg(not(any(feature = "gamma601", feature = "nerdnos")))]
const SRAM_WORKER_TASK: usize = 13 * 1024;

/// V17.3: a lookup-gap Scrypt engine on internal SRAM, or None (logged) when
/// the internal RAM left in operation would fall under
/// [`SRAM_MIN_OPERATING_FREE`]: the caller then uses PSRAM. `workers_left`
/// counts the worker tasks still to start, this one included.
#[cfg(not(any(feature = "gamma601", feature = "nerdnos")))]
fn sram_scrypt_engine(
    app: &App,
    kind: &str,
    gap_log2: u32,
    workers_left: usize,
) -> Option<bdlminer_app::miner::ScryptEngine> {
    use bdlminer_app::miner::{ForeignScratch, ScryptEngine};
    use esp_idf_svc::sys::{
        heap_caps_aligned_alloc, heap_caps_free, heap_caps_get_free_size, heap_caps_get_largest_free_block,
        MALLOC_CAP_8BIT, MALLOC_CAP_INTERNAL,
    };

    unsafe fn free_sram(ptr: *mut u32) {
        heap_caps_free(ptr.cast());
    }

    let words = bdlminer_core::scrypt::scratch_words_for_gap(gap_log2);
    let bytes = words * 4;
    let caps = MALLOC_CAP_INTERNAL | MALLOC_CAP_8BIT;
    let (free, largest) = unsafe { (heap_caps_get_free_size(caps), heap_caps_get_largest_free_block(caps)) };
    let later = bytes + SRAM_LATER_TASKS + workers_left * SRAM_WORKER_TASK;
    let operating = free.saturating_sub(later);
    if operating < SRAM_MIN_OPERATING_FREE || largest < bytes {
        app.log(&format!(
            "[scrypt] {kind}: {} KiB of SRAM refused (internal {} KiB free, block {} KiB, ~{} KiB would stay free in operation, {} KiB needed): PSRAM instead",
            bytes / 1024,
            free / 1024,
            largest / 1024,
            operating / 1024,
            SRAM_MIN_OPERATING_FREE / 1024
        ));
        return None;
    }

    // 32-byte aligned like the PSRAM area.
    let Some(ptr) = core::ptr::NonNull::new(unsafe { heap_caps_aligned_alloc(32, bytes, caps) }.cast::<u32>()) else {
        app.log(&format!("[scrypt] {kind}: SRAM allocation of {} KiB failed: PSRAM instead", bytes / 1024));
        return None;
    };
    // SAFETY: `ptr` holds `bytes` writable bytes, zeroed here so that the
    // words are initialised; `free_sram` releases them with the heap that
    // gave them, and nothing else keeps the pointer.
    let scratch = unsafe {
        core::ptr::write_bytes(ptr.as_ptr(), 0, words);
        ForeignScratch::new(ptr, words, free_sram)
    };
    match ScryptEngine::from_foreign(scratch, gap_log2) {
        Ok(engine) => {
            app.log(&format!(
                "[scrypt] {kind}: {} KiB of SRAM taken, ~{} KiB expected free in operation",
                bytes / 1024,
                operating / 1024
            ));
            Some(engine)
        }
        Err(reason) => {
            app.log(&format!("[scrypt] {kind}: SRAM engine refused ({reason}): PSRAM instead"));
            None
        }
    }
}

/// "128 KiB PSRAM" or "32 KiB SRAM, lookup gap 4", from the area's address.
#[cfg(not(any(feature = "gamma601", feature = "nerdnos")))]
fn scratch_description(engine: &bdlminer_app::miner::ScryptEngine) -> String {
    let addr = engine.scratch_addr();
    // ESP32 external RAM data window.
    let region = if (0x3F80_0000..0x3FC0_0000).contains(&addr) { "PSRAM" } else { "SRAM" };
    let mut text = format!("{} KiB {region}", engine.scratch_bytes() / 1024);
    if engine.gap_log2() != 0 {
        text.push_str(&format!(", lookup gap {}", 1u32 << engine.gap_log2()));
    }
    text
}

fn spawn_pinned(
    name: &'static [u8],
    core: Core,
    priority: u8,
    stack: usize,
    f: impl FnOnce() + Send + 'static,
) -> bool {
    let config = ThreadSpawnConfiguration {
        name: Some(name),
        stack_size: stack,
        priority,
        pin_to_core: Some(core),
        ..Default::default()
    };
    if let Err(e) = config.set() {
        log::warn!("thread configuration failed: {e:?}");
    }
    let spawned = thread::Builder::new().stack_size(stack).spawn(f);
    let _ = ThreadSpawnConfiguration::default().set();
    let started = spawned.is_ok();
    if !started {
        log::error!("could not start {}", String::from_utf8_lossy(name));
        bdlminer_app::runtime::task_failed(bdlminer_app::runtime::task_bit(name));
    }
    started
}

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    let _compat_marker = std::hint::black_box(concat!(env!("BDL_COMPAT_ENV"), "\0"));

    let peripherals = Peripherals::take()?;
    // Bitaxe Gamma 601: the ASIC held in reset before anything else.
    #[cfg(any(feature = "gamma601", feature = "nerdnos"))]
    asic::hold_reset();
    // T-Display-S3 (also on the NerdNOS): GPIO15 keeps the panel powered on
    // battery.
    #[cfg(any(feature = "lilygo-t-display-s3", feature = "nerdnos"))]
    unsafe {
        use esp_idf_svc::sys::{gpio_config, gpio_config_t, gpio_mode_t_GPIO_MODE_OUTPUT, gpio_set_level};
        gpio_set_level(15, 1);
        gpio_config(&gpio_config_t { pin_bit_mask: 1 << 15, mode: gpio_mode_t_GPIO_MODE_OUTPUT, ..std::mem::zeroed() });
        gpio_set_level(15, 1);
    }
    #[cfg(feature = "m5stickc-plus2")]
    m5stickc::hold_power(peripherals.pins.gpio4);
    // Started on USB, the board's screen and IMU are only powered from the
    // moment the hold is on: give them time (an ST7789 needs 120 ms) first.
    #[cfg(feature = "m5stickc-plus2")]
    thread::sleep(Duration::from_millis(300));
    #[cfg(feature = "m5stickc-plus2")]
    let (imu, sensor) = (m5stickc::imu(), "imu");
    // ASIC boards: the driver's thermometer (ASIC diode or board sensor on the
    // Gamma, NTC on the NerdNOS), which their own safety needs read.
    #[cfg(any(feature = "gamma601", feature = "nerdnos"))]
    let (imu, sensor): (Option<Box<dyn Fn() -> f32 + Send + Sync>>, _) = (Some(Box::new(asic::temperature)), "asic");
    #[cfg(not(any(feature = "m5stickc-plus2", feature = "gamma601", feature = "nerdnos")))]
    let (imu, sensor) = (None, "imu");
    let sysloop = EspSystemEventLoop::take()?;
    let nvs = EspDefaultNvsPartition::take()?;
    let storage: Arc<Mutex<dyn Storage>> = Arc::new(Mutex::new(nvs::NvsStorage));
    let clock = Arc::new(EspClock::new(bdlminer_app::settings::DEFAULT_TIMEZONE));
    let espsystem = Arc::new(EspSystem { ip: Mutex::new(String::new()), ssid: Mutex::new(String::new()), imu, sensor });
    let mut boot = [0u8; 4];
    system::random(&mut boot);
    let app = App::new(Platform {
        board: board_profile(),
        clock: clock.clone(),
        storage,
        system: espsystem.clone(),
        console: Box::new(|line| println!("{line}")),
        mac: system::mac(),
        boot_id: u32::from_le_bytes(boot),
        random: Arc::new(system::random),
    });
    let settings = app.settings();
    EspClock::new(&settings.timezone); // the configured time zone
    app.log_configuration();
    app.log(&format!("[boot] reset reason: {}", espsystem.boot_reason()));
    ota::begin_trial(&app);
    crash::begin(&app);
    #[cfg(feature = "display")]
    if display::begin(&app) {
        let version = format!("v{} (Rust)", bdlminer_app::platform::FW_VERSION);
        display::message("BDLMiner V3", app.board.name, &version);
    } else {
        app.log("[ui] display could not start");
    }
    // The ASIC board's regulator, sensors and chip (still off), after the
    // screen: the Gamma's shares its I2C bus.
    #[cfg(any(feature = "gamma601", feature = "nerdnos"))]
    asic::begin(&app);

    // WiFi: keep the network the driver saved (also the C++ portal's).
    let mut wifi = BlockingWifi::wrap(wifi::driver(peripherals.modem, sysloop.clone(), nvs)?, sysloop)?;
    let saved = wifi::saved_station();
    wifi.set_configuration(&Wifi::Client(wifi::station_config()))?;
    if let Ok(name) = std::ffi::CString::new(app.hostname.clone()) {
        let netif = unsafe { esp_idf_svc::sys::esp_netif_get_handle_from_ifkey(c"WIFI_STA_DEF".as_ptr()) };
        if !netif.is_null() {
            unsafe { esp_idf_svc::sys::esp_netif_set_hostname(netif, name.as_ptr()) };
        }
    }
    wifi.start()?;
    unsafe { esp_idf_svc::sys::esp_wifi_set_ps(esp_idf_svc::sys::wifi_ps_type_t_WIFI_PS_NONE) };
    let mut networks: Vec<(String, String)> = saved.iter().cloned().collect();
    for (ssid, pass) in [(&settings.wifi2_ssid, &settings.wifi2_pass), (&settings.wifi3_ssid, &settings.wifi3_pass)] {
        if !ssid.is_empty() {
            networks.push((ssid.clone(), pass.clone()));
        }
    }
    // Without a payout address there is nothing useful to mine for.
    // The saved network gets a second try: after a crash the access point
    // may still hold the previous association for a while.
    let joined = !settings.btc_address.is_empty()
        && networks.iter().enumerate().any(|(i, (ssid, pass))| {
            app.log(&format!("[wifi] trying \"{ssid}\""));
            let saved_first = i == 0 && saved.is_some();
            wifi::join(ssid, pass, 15_000, saved_first)
                || (saved_first && {
                    app.log(&format!("[wifi] trying \"{ssid}\" again"));
                    thread::sleep(Duration::from_secs(2));
                    wifi::join(ssid, pass, 15_000, true)
                })
        });
    if !joined {
        portal::run(app.clone(), &mut wifi);
    }
    let ip = wifi::station_ip().unwrap_or_default();
    if let Ok(mut lock) = espsystem.ip.lock() {
        *lock = ip.clone();
    }
    if let Ok(mut lock) = espsystem.ssid.lock() {
        *lock = wifi::saved_station().map(|w| w.0).unwrap_or_default();
    }
    app.log(&format!("[wifi] connected, IP {ip}"));
    app.log(&format!("[mem] {}", system::memory()));
    let _sntp = EspSntp::new_default()?;

    // One miner per core. With a working SHA peripheral, the hardware miner
    // gets the last core to itself (WiFi runs on core 0) at priority 19 and
    // software runs on the others, as in the C++ firmware.
    app.miner.load_stats();
    // ASIC boards: the chip mines, through its Rust driver.
    #[cfg(any(feature = "gamma601", feature = "nerdnos"))]
    if app.miner.algo() == bdlminer_core::work::Algo::Scrypt {
        app.log("[miner] Scrypt is not supported by this SHA-256d ASIC board");
    } else if !asic::start(app.clone()) {
        app.log("[miner] ASIC task could not start");
    }
    #[cfg(not(any(feature = "gamma601", feature = "nerdnos")))]
    {
        if app.miner.algo() == bdlminer_core::work::Algo::Scrypt {
            use bdlminer_app::miner::ScryptEngine;

            #[cfg(any(esp32, esp32s3))]
            let cores: &[Core] = match SCRYPT_CORES_MODE {
                1 => &[Core::Core1],
                0 => &[Core::Core0],
                _ => &[Core::Core1, Core::Core0],
            };

            #[cfg(not(any(esp32, esp32s3)))]
            let cores: &[Core] = &[Core::Core0];

            app.log(&format!(
                "[scrypt] V17.0 worker mode: {}",
                match SCRYPT_CORES_MODE {
                    1 => "core1-only (diagnostic build)",
                    0 => "core0-only (diagnostic build)",
                    _ => "dual",
                }
            ));
            if SCRYPT_STAGGER_MS != 0 {
                app.log(&format!(
                    "[scrypt] V17.1 start stagger: {SCRYPT_STAGGER_MS} ms (experimental build)"
                ));
            }

            for (i, &core) in cores.iter().enumerate() {
                // Named by core, as in the dual build, so that per-worker
                // figures compare across the V17.0 modes.
                let on_core1 = matches!(core, Core::Core1);
                let kind = if on_core1 { "scrypt0" } else { "scrypt1" };

                // V17.3: a lookup-gap work area in internal SRAM when this
                // build asks for one and the heap can spare it; otherwise
                // the full 128 KiB from the heap (PSRAM), as before.
                let gap = if on_core1 { SCRYPT_SRAM_GAP_CORE1 } else { SCRYPT_SRAM_GAP_CORE0 };
                let sram = if gap != 0 {
                    sram_scrypt_engine(&app, kind, gap, cores.len() - i)
                } else {
                    None
                };
                let mut hasher = match sram {
                    Some(hasher) => hasher,
                    None => match ScryptEngine::try_new() {
                        Ok(hasher) => hasher,
                        Err(_) => {
                            app.log("[miner] Not enough heap for Scrypt worker");
                            break;
                        }
                    },
                };
                let area = scratch_description(&hasher);

                // Every worker is tested through its own code path (V17.3:
                // the engines may differ).
                app.log(&format!("[scrypt] Running cryptographic self-test ({kind}, {area})"));

                match hasher.self_test() {
                    Ok(()) => {
                        app.log("[scrypt] Native rotations: PASS");
                        app.log("[scrypt] Salsa20/8 RFC7914: PASS");
                        app.log("[scrypt] Scrypt RFC7914: PASS");
                        app.log("[scrypt] Litecoin genesis PoW: PASS");
                    }
                    Err(reason) => {
                        app.log(&format!(
                            "[scrypt] SELF-TEST FAILED: {reason}"
                        ));
                        app.log("[miner] Scrypt mining disabled");
                        break;
                    }
                }

                #[cfg(target_arch = "xtensa")]
                if i == 0 {
                    match hasher.profile_cycles() {
                        None => app.log("[profile] skipped: lookup-gap engine (needs the full 128 KiB)"),
                        Some(first) => {
                            app.log("[profile] Xtensa V9");

                            let mut samples = [first; 7];

                            for sample in samples.iter_mut().skip(1) {
                                *sample = hasher.profile_cycles().unwrap_or(first);
                            }

                            let mut p = [0u32; 7];

                            for metric in 0..7 {
                                let mut values =
                                    samples.map(|sample| sample[metric]);

                                values.sort_unstable();

                                p[metric] = values[3];

                                app.log(&format!(
                                    "[profile] metric {metric}: min={} median={} max={}",
                                    values[0],
                                    values[3],
                                    values[6]
                                ));
                            }

                            let labels = [
                                "Salsa20/8",
                                "BlockMix",
                                "HMAC + PBKDF2 initial",
                                "ROMix fill",
                                "ROMix random",
                                "PBKDF2 final",
                                "Scrypt total",
                            ];

                            for (label, cycles) in
                                labels.iter().zip(p)
                            {
                                app.log(&format!(
                                    "[profile] {label}: {cycles} cycles"
                                ));
                            }

                            app.log("[profile] Complete");
                        }
                    }
                }

                let Some(engine) = app.miner.register_engine(kind) else {
                    break;
                };

                let miner = app.miner.clone();
                let hasher_addr = hasher.scratch_addr();

                let options = WorkerOptions {
                    owns_core: false,
                    pause: Duration::from_millis(1),
                };

                let name: &'static [u8] = if on_core1 {
                    b"scrypt0\0"
                } else {
                    b"scrypt1\0"
                };

                // V17.1: the second worker starts SCRYPT_STAGGER_MS later.
                let stagger = Duration::from_millis((SCRYPT_STAGGER_MS * i as u32) as u64);

                if spawn_pinned(name, core, 1, 12 * 1024, move || {
                    if SCRYPT_STAGGER_MS != 0 {
                        while !miner.stopping() && !miner.board_valid() {
                            thread::sleep(Duration::from_millis(1));
                        }
                        thread::sleep(stagger);
                    }
                    run_worker(&miner, engine, &mut hasher, options);
                }) {
                    app.log(&format!(
                        "[miner] {kind} started on {core:?} ({area} at {:p})",
                        hasher_addr as *const u8
                    ));
                    app.log(&format!("[mem] {}", system::memory()));
                } else {
                    app.log(&format!("[miner] {kind} task could not start"));
                    break;
                }
            }
        } else {
        let caps = {
            let app = app.clone();
            hwsha::init(move |line| app.log(line))
        };
        // Single-core chips (ESP32-S2, ESP32-C3): one miner, next to WiFi.
        #[cfg(any(esp32, esp32s3))]
        let cores: &[Core] = &[Core::Core1, Core::Core0];
        #[cfg(not(any(esp32, esp32s3)))]
        let cores: &[Core] = &[Core::Core0];
        for (i, &core) in cores.iter().enumerate() {
            let hardware = caps.hardware && i == 0;
            let kind = if hardware { "hw" } else { "sw" };
            let Some(engine) = app.miner.register_engine(kind) else { break };
            // Original ESP32: a second work hashed in the idle cycles of the
            // hardware loop, counted as its own engine.
            let fill = if hardware && caps.fill { app.miner.register_engine("fill") } else { None };
            let miner = app.miner.clone();
            // On a single core the network needs the CPU more than any miner.
            let owns_core = hardware && cores.len() > 1;
            // A real sleep (one tick): the idle task and lower priorities run.
            let options = WorkerOptions { owns_core, pause: Duration::from_millis(1) };
            let name: &'static [u8] = if i == 0 { b"miner0\0" } else { b"miner1\0" };
            let priority = if owns_core { 19 } else { 1 };
            spawn_pinned(name, core, priority, 8 * 1024, move || {
                if hardware {
                    run_worker(&miner, engine, &mut hwsha::HardwareEngine::new(fill), options);
                } else {
                    run_worker(&miner, engine, &mut hwsha::SoftwareEngine, options);
                }
            });
            app.log(&format!("[miner] miner{i} engine={kind} core={core:?}"));
            if fill.is_some() {
                app.log("[miner] engine=fill: a second work in the idle cycles of miner0");
            }
        }
        }
    }
    // MQTT for Home Assistant, when a broker is set.
    if !settings.mqtt_host.is_empty() {
        let (app, networks) = (app.clone(), networks.clone());
        spawn_pinned(b"mqtt\0", Core::Core0, 1, 8 * 1024, move || {
            let net = wifi::EspNetwork {
                tcp: TcpNetwork { poll: Duration::from_millis(200), random: system::random },
                networks,
            };
            bdlminer_app::mqtt::run(&net, &app, &app.mqtt);
        });
    }
    {
        let app = app.clone();
        spawn_pinned(b"stratum\0", Core::Core0, 3, 20 * 1024, move || {
            let net = wifi::EspNetwork {
                tcp: TcpNetwork { poll: Duration::from_millis(20), random: system::random },
                networks,
            };
            pool::run(&net, &app.pool_config, &app.miner, &app.pool, &*app.clock);
        });
    }
    {
        let app = app.clone();
        // Notifications, the anonymous statistics report and GitHub updates
        // share one HTTPS task (one TLS connection at a time).
        spawn_pinned(b"notify\0", Core::Core0, 1, 14 * 1024, move || {
            let mut share = bdlminer_app::share::Share::default();
            let mut remote = bdlminer_app::remote::Remote::default();
            let firmware = ota::EspFirmware { app: app.clone() };
            // Each service's requests are measured (internal RAM before and
            // after), to find the one that keeps memory.
            let free = || app.system.heap_detail().internal_free;
            use bdlminer_app::runtime::track_service as track;
            loop {
                track(0, free, || app.notifier.poll(&EspHttp));
                track(1, free, || share.poll(&app, &EspHttp, wifi::link_up()));
                track(2, free, || app.updater.poll(&app, &EspHttp, &firmware, wifi::link_up()));
                track(3, free, || app.market.poll(&app, &EspHttp, wifi::link_up()));
                track(4, free, || remote.poll(&app, &EspHttp, wifi::link_up()));
                track(5, free, || app.block_status.poll(&app, &EspHttp, wifi::link_up()));
                thread::sleep(Duration::from_secs(5));
            }
        });
    }
    #[cfg(feature = "display")]
    let events = {
        let events = display::Events::new(app.brightness());
        let (app, system, ui) = (app.clone(), espsystem.clone(), events.clone());
        spawn_pinned(b"ui\0", Core::Core0, 2, 10 * 1024, move || display::run(app, system, ui));
        events
    };
    #[cfg(not(feature = "display"))]
    let events = std::sync::Arc::new(bdlminer_app::watch::NoIndicators);
    let _server = http::start(app.clone())?;
    // http://<host name>.local/ on the local network.
    let _mdns = match esp_idf_svc::mdns::EspMdns::take() {
        Ok(mut mdns) => {
            let ok = mdns.set_hostname(&app.hostname).is_ok()
                && mdns.set_instance_name(format!("BDLMiner {}", app.board.name)).is_ok()
                && mdns.add_service(None, "_http", "_tcp", 80, &[]).is_ok();
            if !ok {
                app.log("[web] mDNS could not announce the dashboard");
            }
            Some(mdns)
        }
        Err(e) => {
            app.log(&format!("[web] mDNS unavailable: {e}"));
            None
        }
    };
    app.log(&format!("[web] dashboard on http://{ip}/ (http://{}.local/)", app.hostname));
    app.log(&format!("[mem] all tasks started: {}", system::memory()));

    let mut last_tick = clock.millis();
    let mut last_log = last_tick;
    loop {
        app.miner.renew_safety();
        let now = clock.millis();
        if now.wrapping_sub(last_tick) >= 1000 {
            last_tick = now;
            app.second_tick(&*events);
            ota::poll_trial(&app);
            clock_from_pool(&app);
            // Gamma: frequency, voltage and fan as the settings now say.
            #[cfg(feature = "gamma601")]
            asic::apply_settings(&app);
            if let Some(why) = app.restart_due().or_else(|| app.watch.take_restart()) {
                app.prepare_restart(&why);
                thread::sleep(Duration::from_millis(500));
                unsafe { esp_idf_svc::sys::esp_restart() };
            }
        }
        if now.wrapping_sub(last_log) >= 30_000 {
            last_log = now;
            let s = app.miner.stats();
            app.log(&format!(
                "[stats] {:.2} kH/s | shares {} ok / {} rejected | best {:.6} (ever {:.6}) | {} | {}",
                app.miner.hashrate() / 1000.0,
                s.accepted,
                s.rejected,
                s.session_best_diff,
                s.best_diff,
                app.pool.status(),
                system::memory()
            ));
        }
        thread::sleep(Duration::from_millis(20));
    }
}
