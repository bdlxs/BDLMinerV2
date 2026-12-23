//! Run-time counters shown in the diagnostics, as the C++ firmware's
//! runtime.h and tls.h: the services that could not start (a bit per task,
//! `task_failures`) and the TLS handshakes of the HTTPS requests (`tls`).

use std::sync::atomic::{AtomicI32, AtomicU16, AtomicU32, Ordering};

/// A bit per task, the values of the C++ firmware's `runtime::Task`.
pub mod task {
    pub const MINER: u16 = 1;
    pub const NETWORK: u16 = 2;
    pub const MARKET: u16 = 4;
    pub const MQTT: u16 = 8;
    pub const NOTIFY: u16 = 16;
    pub const WEB: u16 = 32;
}

static TASK_FAILURES: AtomicU16 = AtomicU16::new(0);

/// The task bit of a FreeRTOS task name ("scrypt0", "stratum\0", ...); 0 for
/// a task the diagnostics do not report (the screen).
pub fn task_bit(name: &[u8]) -> u16 {
    let name = name.strip_suffix(b"\0").unwrap_or(name);
    if name.starts_with(b"scrypt") || name.starts_with(b"miner") {
        task::MINER
    } else {
        match name {
            b"stratum" => task::NETWORK,
            b"market" => task::MARKET,
            b"mqtt" => task::MQTT,
            b"notify" => task::NOTIFY,
            b"web" => task::WEB,
            _ => 0,
        }
    }
}

/// Records a task that could not start.
pub fn task_failed(bit: u16) {
    TASK_FAILURES.fetch_or(bit, Ordering::Relaxed);
}

pub fn task_failures() -> u16 {
    TASK_FAILURES.load(Ordering::Relaxed)
}

/// TLS handshakes since boot. On the ESP32 a handshake is timed with the
/// connection that carries it (TCP connect, TLS handshake and request
/// headers: esp_http_client does them in one call).
pub struct TlsProfile {
    pub handshakes: u32,
    pub failures: u32,
    pub total_ms: u64,
    pub last_ms: u32,
}

static TLS_HANDSHAKES: AtomicU32 = AtomicU32::new(0);
static TLS_FAILURES: AtomicU32 = AtomicU32::new(0);
/// No 64-bit atomics on the Xtensa ESP32: 32 bits hold 49 days of handshakes.
static TLS_TOTAL_MS: AtomicU32 = AtomicU32::new(0);
static TLS_LAST_MS: AtomicU32 = AtomicU32::new(0);

pub fn tls_handshake(ok: bool, elapsed_ms: u32) {
    TLS_HANDSHAKES.fetch_add(1, Ordering::Relaxed);
    if !ok {
        TLS_FAILURES.fetch_add(1, Ordering::Relaxed);
    }
    TLS_LAST_MS.store(elapsed_ms, Ordering::Relaxed);
    TLS_TOTAL_MS.fetch_add(elapsed_ms, Ordering::Relaxed);
}

pub fn tls_profile() -> TlsProfile {
    TlsProfile {
        handshakes: TLS_HANDSHAKES.load(Ordering::Relaxed),
        failures: TLS_FAILURES.load(Ordering::Relaxed),
        total_ms: TLS_TOTAL_MS.load(Ordering::Relaxed) as u64,
        last_ms: TLS_LAST_MS.load(Ordering::Relaxed),
    }
}

/// The HTTPS services of the notify task, in the order of `SERVICES`.
pub const SERVICES: [&str; 6] = ["notify", "share", "update", "market", "remote", "block_status"];

/// Internal RAM kept by each service's HTTPS requests: the free internal RAM
/// after a poll that made a request, minus before it, added up. Other tasks
/// allocate at the same time, so one reading means little; a total that
/// keeps falling over hours points at the service that leaks.
static SERVICE_REQUESTS: [AtomicU32; SERVICES.len()] = [const { AtomicU32::new(0) }; SERVICES.len()];
static SERVICE_NET_BYTES: [AtomicI32; SERVICES.len()] = [const { AtomicI32::new(0) }; SERVICES.len()];

/// Runs one poll of service `index` and, when it made an HTTPS request (a
/// handshake was counted), records the change of the free internal RAM.
pub fn track_service(index: usize, internal_free: impl Fn() -> u32, poll: impl FnOnce()) {
    let handshakes = TLS_HANDSHAKES.load(Ordering::Relaxed);
    let before = internal_free();
    poll();
    if index >= SERVICES.len() || TLS_HANDSHAKES.load(Ordering::Relaxed) == handshakes {
        return;
    }
    let change = internal_free() as i64 - before as i64;
    SERVICE_REQUESTS[index].fetch_add(1, Ordering::Relaxed);
    SERVICE_NET_BYTES[index].fetch_add(change.clamp(i32::MIN as i64, i32::MAX as i64) as i32, Ordering::Relaxed);
}

/// (service, polls with a request, net change of free internal RAM in bytes).
pub fn service_memory() -> Vec<(&'static str, u32, i32)> {
    SERVICES
        .iter()
        .enumerate()
        .map(|(i, name)| {
            (*name, SERVICE_REQUESTS[i].load(Ordering::Relaxed), SERVICE_NET_BYTES[i].load(Ordering::Relaxed))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The counters are global: the tests that touch them run one at a time.
    static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn task_bits() {
        assert_eq!(task_bit(b"scrypt0\0"), task::MINER);
        assert_eq!(task_bit(b"miner1\0"), task::MINER);
        assert_eq!(task_bit(b"stratum\0"), task::NETWORK);
        assert_eq!(task_bit(b"notify"), task::NOTIFY);
        assert_eq!(task_bit(b"mqtt\0"), task::MQTT);
        assert_eq!(task_bit(b"ui\0"), 0);
    }

    #[test]
    fn counters() {
        let _serial = SERIAL.lock().unwrap();
        let before = tls_profile();
        tls_handshake(true, 120);
        tls_handshake(false, 30);
        let after = tls_profile();
        assert_eq!(after.handshakes - before.handshakes, 2);
        assert_eq!(after.failures - before.failures, 1);
        assert_eq!(after.total_ms - before.total_ms, 150);
        task_failed(task::MQTT);
        assert_ne!(task_failures() & task::MQTT, 0);
    }

    #[test]
    fn service_tracking() {
        let _serial = SERIAL.lock().unwrap();
        use std::cell::Cell;
        let free = Cell::new(70_000u32);
        // A poll without a request is not counted.
        track_service(4, || free.get(), || free.set(69_000));
        // One with a request keeps 300 bytes.
        track_service(
            4,
            || free.get(),
            || {
                tls_handshake(true, 10);
                free.set(free.get() - 300);
            },
        );
        let (name, requests, net) = service_memory()[4];
        assert_eq!((name, requests, net), ("remote", 1, -300));
    }
}
