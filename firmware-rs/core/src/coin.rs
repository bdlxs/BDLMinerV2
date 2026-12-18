//! Supported chains: SHA-256d ones, plus the scrypt chains Litecoin and
//! Dogecoin. A pool supplies the actual chain's jobs: choosing a profile cannot
//! change the chain served by an arbitrary endpoint.

use crate::work::Algo;

/// Stored as a number: existing records keep BTC = 0 and BCH = 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[repr(u8)]
pub enum Coin {
    #[default]
    Btc = 0,
    Bch = 1,
    Bsv = 2,
    Xec = 3,
    Dgb = 4,
    Ppc = 5,
    Auto = 6,
    Lcc = 7,
    /// Litecoin (scrypt).
    Ltc = 8,
    /// Dogecoin (scrypt, merge-mined with Litecoin by most pools).
    Doge = 9,
}

pub const COUNT: u8 = 10;

/// Extracts the host from an endpoint and returns its public pool group identifier.
/// Used for telemetry and known-pool detection.
pub fn public_pool_group(host: &str) -> &'static str {
    const DOMAINS: [&str; 25] = [
        "public-pool.io",
        "nerdminers.org",
        "nerdminer.io",
        "ckpool.org",
        "ocean.xyz",
        "braiins.com",
        "viabtc.com",
        "f2pool.com",
        "antpool.com",
        "bdl-pool.com",
        "solopool.org",
        "kano.is",
        "atlaspool.io",
        "solomining.de",
        "satoshiradio.nl",
        "noderunners.network",
        "d-central.tech",
        "mining-dutch.nl",
        "luxor.tech",
        "nicehash.com",
        "secpool.com",
        "spiderpool.com",
        "hmpool.io",
        "molepool.com",
        "peermining.org",
    ];
    let host = host.strip_suffix('.').unwrap_or(host).as_bytes();
    if host.is_empty() || host.len() > 253 || host[0] == b'.' {
        return "other";
    }
    for (i, &c) in host.iter().enumerate() {
        let ok = c.is_ascii_alphanumeric() || c == b'-' || (c == b'.' && i > 0 && host[i - 1] != b'.');
        if !ok {
            return "other";
        }
    }
    for domain in DOMAINS {
        let n = domain.len();
        if host.len() >= n
            && (host.len() == n || host[host.len() - n - 1] == b'.')
            && host[host.len() - n..].eq_ignore_ascii_case(domain.as_bytes())
        {
            return domain;
        }
    }
    "other"
}

impl Coin {
    pub const ALL: [Coin; 10] = [
        Coin::Btc,
        Coin::Bch,
        Coin::Bsv,
        Coin::Xec,
        Coin::Dgb,
        Coin::Ppc,
        Coin::Auto,
        Coin::Lcc,
        Coin::Ltc,
        Coin::Doge,
    ];

    pub fn from_id(id: u32) -> Option<Coin> {
        Self::ALL.get(id as usize).copied()
    }
    pub fn id(self) -> u8 {
        self as u8
    }
    pub fn ticker(self) -> &'static str {
        ["BTC", "BCH", "BSV", "XEC", "DGB", "PPC", "AUTO", "LCC", "LTC", "DOGE"][self as usize]
    }
    pub fn name(self) -> &'static str {
        [
            "Bitcoin",
            "Bitcoin Cash",
            "Bitcoin SV",
            "eCash",
            "DigiByte",
            "Peercoin",
            "AUTO — Universal SHA-256d",
            "Litecoin Cash",
            "Litecoin (scrypt)",
            "Dogecoin (scrypt)",
        ][self as usize]
    }
    pub fn from_ticker(value: &str) -> Option<Coin> {
        Self::ALL.into_iter().find(|c| c.ticker() == value)
    }
    /// The proof-of-work function of the chain.
    pub fn algo(self) -> Algo {
        match self {
            Coin::Ltc | Coin::Doge => Algo::Scrypt,
            _ => Algo::Sha256d,
        }
    }
    pub fn bitcoin_data(self) -> bool {
        self == Coin::Btc
    }
    pub fn is_auto(self) -> bool {
        self == Coin::Auto
    }
    pub fn halving_interval(self) -> u32 {
        match self {
            Coin::Dgb | Coin::Ppc | Coin::Auto | Coin::Lcc | Coin::Doge => 0,
            Coin::Ltc => 840_000,
            _ => 210_000,
        }
    }
    /// CashAddr prefix for network 0 main, 1 test, 2 regtest.
    /// AUTO mode: no specific prefix
    pub fn cash_prefix(self, network: usize) -> Option<&'static str> {
        const BCH: [&str; 3] = ["bitcoincash", "bchtest", "bchreg"];
        const XEC: [&str; 3] = ["ecash", "ectest", "ecregtest"];
        const LCC: [&str; 3] = ["litecoincash", "lcctest", "lccreg"];
        match self {
            Coin::Bch => BCH.get(network).copied(),
            Coin::Xec => XEC.get(network).copied(),
            Coin::Lcc => LCC.get(network).copied(),
            _ => None,
        }
    }
    /// DigiByte Core: BLOCK_VERSION_ALGO = 15 << 8, BLOCK_VERSION_SHA256D =
    /// 2 << 8 (zero is Scrypt). Algorithm bits must also stay out of rolling.
    /// Litecoin Cash: POW_TYPE bits (16-23) must not be rolled.
    /// AUTO mode: accept any SHA-256d job
    pub fn job_compatible(self, version: u32, rolling_mask: u32) -> bool {
        if self.algo() == Algo::Scrypt {
            return rolling_mask == 0;
        }
        if self == Coin::Auto {
            return true;
        }
        if self == Coin::Dgb {
            return version & 0x0000_0f00 == 0x0000_0200 && rolling_mask & 0x0000_0f00 == 0;
        }
        if self == Coin::Lcc {
            return rolling_mask & 0x00ff_0000 == 0;
        }
        true
    }
    /// Rejects payout addresses that clearly belong to another chain. Legacy
    /// encodings can overlap and pools may use account names: those pass.
    /// AUTO mode: accept any valid address format
    pub fn address_compatible(self, user: &str) -> bool {
        if self == Coin::Auto {
            return true;
        }
        let user = user.split('.').next().unwrap_or("").to_ascii_lowercase();
        for cash in [Coin::Bch, Coin::Xec] {
            for net in 0..3 {
                let prefix = format!("{}:", cash.cash_prefix(net).unwrap_or_default());
                if user.starts_with(&prefix) {
                    return self == cash;
                }
            }
        }
        // Peercoin signet shares Bitcoin's tb HRP.
        if user.starts_with("tb1") {
            return matches!(self, Coin::Btc | Coin::Ppc);
        }
        let starts = |list: &[&str]| list.iter().any(|p| user.starts_with(p));
        if starts(&["bc1", "bcrt1"]) {
            return self == Coin::Btc;
        }
        if starts(&["dgb1", "dgbt1", "dgbrt1"]) {
            return self == Coin::Dgb;
        }
        if starts(&["pc1", "tpc1", "pcrt1"]) {
            return self == Coin::Ppc;
        }
        if starts(&["lcc1", "lcct1", "lccrt1"]) {
            return self == Coin::Lcc;
        }
        if starts(&["ltc1", "tltc1", "rltc1"]) {
            return self == Coin::Ltc;
        }
        true
    }
    /// Rejects known single-chain services when changing chain. Custom
    /// endpoints remain the operator's responsibility.
    /// AUTO mode: allow any pool, let the pool's jobs determine the chain.
    pub fn pool_compatible(self, endpoint: &str) -> bool {
        if self == Coin::Auto {
            return true;
        }
        let mut host = endpoint;
        if let Some(i) = host.find("://") {
            host = &host[i + 3..];
        }
        let host = host.split([':', '/']).next().unwrap_or("");
        let mut host: String =
            host.chars().filter(|c| !c.is_ascii_whitespace()).collect::<String>().to_ascii_lowercase();
        if host.ends_with('.') {
            host.pop();
        }
        // Scrypt-only services (they merge-mine Litecoin and Dogecoin).
        const SCRYPT_ONLY: [&str; 2] = ["litesolo.org", "litecoinpool.org"];
        if SCRYPT_ONLY.iter().any(|d| host == *d || host.ends_with(&format!(".{d}"))) {
            return self.algo() == Algo::Scrypt;
        }
        const ENDPOINTS: [(&str, Coin); 10] = [
            ("b4c.f2pool.com", Coin::Bch),
            ("bch.hmpool.io", Coin::Bch),
            ("xec.hmpool.io", Coin::Xec),
            ("bch.solopool.org", Coin::Bch),
            ("xec.solopool.org", Coin::Xec),
            ("bsv.solopool.org", Coin::Bsv),
            ("dgb.solopool.org", Coin::Dgb),
            ("bsv.molepool.com", Coin::Bsv),
            ("xec.molepool.com", Coin::Xec),
            ("peermining.org", Coin::Ppc),
        ];
        if let Some((_, id)) = ENDPOINTS.iter().find(|(h, _)| *h == host) {
            return self == *id;
        }
        if self == Coin::Btc {
            return true;
        }
        const BTC_ONLY: [&str; 6] =
            ["public-pool.io", "nerdminers.org", "nerdminer.io", "ckpool.org", "ocean.xyz", "braiins.com"];
        !BTC_ONLY.contains(&public_pool_group(&host))
    }
    /// Why this pool cannot be used for the coin, `None` when it can.
    pub fn pool_error(self, host: &str, _protocol: u8) -> Option<&'static str> {
        if !self.pool_compatible(host) {
            return Some("Choose a pool for the selected cryptocurrency");
        }
        None
    }
    /// Version rolling mask per coin: bits that may be rolled by the ASIC.
    /// LCC (Litecoin Cash) uses bits 16-23 for POW_TYPE which must not be rolled.
    /// DGB uses bits 8-11 for algorithm ID which must not be rolled.
    /// Scrypt chains (LTC, DOGE): no version rolling.
    /// AUTO mode: conservative, only roll standard nVersion bits (0-7, 20-31).
    pub fn version_mask(self) -> u32 {
        match self {
            Coin::Lcc => 0x1fffe000 & !0x00ff0000,  // Exclude POW_TYPE bits 16-23
            Coin::Dgb => 0x1fffe000 & !0x00000f00,  // Exclude algorithm bits 8-11
            Coin::Ltc | Coin::Doge => 0,            // Scrypt pools do not roll the version
            Coin::Auto => 0x1fffe000 & !0x00ff0f00, // Conservative: exclude both LCC POW_TYPE and DGB algo bits
            _ => 0x1fffe000,                        // BTC, BCH, BSV, XEC, PPC: standard BIP320 bits 13-31
        }
    }
}
