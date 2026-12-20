// Supported chains share SHA-256d. A pool supplies the actual chain's jobs;
// choosing a profile cannot change the chain served by an arbitrary endpoint.
#pragma once
#include <cstdint>
#include <string>
#include <algorithm>
#include <cctype>
#include "public_pool.h"

namespace coin {
// Append IDs: existing records keep BTC=0 and BCH=1.
enum Id : uint8_t { BTC = 0, BCH = 1, BSV = 2, XEC = 3, DGB = 4, PPC = 5, AUTO = 6, LCC = 7, LTC = 8, DOGE = 9, Count };
// What the user chooses; the coin is detected from the payout address (coin_detect.h).
enum Algo : uint8_t { SHA256D = 0, SCRYPT = 1 };
inline bool valid(unsigned id) { return id < Count; }
inline bool isAuto(unsigned id) { return id == AUTO; }
inline const char *ticker(unsigned id) {
    static const char *const values[] = {"BTC", "BCH", "BSV", "XEC", "DGB", "PPC", "AUTO", "LCC", "LTC", "DOGE"};
    return valid(id) ? values[id] : "unknown";
}
inline const char *name(unsigned id) {
    static const char *const values[] = {"Bitcoin", "Bitcoin Cash", "Bitcoin SV", "eCash", "DigiByte", "Peercoin", "AUTO — Universal SHA-256d", "Litecoin Cash", "Litecoin", "Dogecoin"};
    return valid(id) ? values[id] : "Unknown";
}
inline unsigned fromTicker(const char *value) {
    for (unsigned id = 0; id < Count; ++id) if (value && !std::strcmp(value, ticker(id))) return id;
    return Count;
}
inline bool bitcoinData(unsigned id) { return id == BTC; }
// Mainnet output encodings, for showing a coinbase's payees. Cash coins are
// shown in their legacy Base58 form (same version bytes as Bitcoin).
struct Params { uint8_t p2pkh, p2sh; const char *hrp; };
inline Params params(unsigned id) {
    switch (id) {
        case DGB: return {30, 63, "dgb"};
        case PPC: return {55, 117, "pc"};
        case LCC: return {28, 50, "lcc"};
        case LTC: return {48, 50, "ltc"};
        case DOGE: return {30, 22, nullptr};
        default: return {0, 5, "bc"};
    }
}
inline unsigned halvingInterval(unsigned id) {
    if (id == LTC) return 840000;
    return valid(id) && id != DGB && id != PPC && id != AUTO && id != LCC && id != DOGE ? 210000 : 0;
}
inline Algo algoOf(unsigned id) { return id == LTC || id == DOGE ? SCRYPT : SHA256D; }
// Firmware up to 2.6.x knows coins 0-7: newer ones are stored as AUTO.
inline uint8_t legacyId(unsigned id) { return id <= LCC ? uint8_t(id) : uint8_t(AUTO); }
inline const char *cashPrefix(unsigned id, unsigned network = 0) {
    static const char *const bch[] = {"bitcoincash", "bchtest", "bchreg"};
    static const char *const xec[] = {"ecash", "ectest", "ecregtest"};
    static const char *const lcc[] = {"litecoincash", "lcctest", "lccreg"};
    // AUTO mode: no specific prefix
    return network < 3 ? (id == BCH ? bch[network] : id == XEC ? xec[network] : id == LCC ? lcc[network] : nullptr) : nullptr;
}
inline bool jobCompatible(unsigned id, uint32_t version, uint32_t rollingMask) {
    // AUTO mode: accept any SHA-256d job
    if (id == AUTO) return true;
    // DigiByte Core: BLOCK_VERSION_ALGO = 15 << 8, BLOCK_VERSION_SHA256D =
    // 2 << 8 (zero is Scrypt). Algorithm bits must also be excluded from
    // version rolling.
    if (id == DGB) return ((version & 0x00000f00u) == 0x00000200u && !(rollingMask & 0x00000f00u));
    // Litecoin Cash: POW_TYPE bits (16-23) must not be rolled
    if (id == LCC) return (rollingMask & 0x00ff0000u) == 0;
    return true;
}
inline bool addressCompatible(unsigned id, std::string user) {
    // AUTO mode: accept any valid address format
    if (id == AUTO) return true;
    user = user.substr(0, user.find('.'));
    std::transform(user.begin(), user.end(), user.begin(), [](unsigned char c) { return std::tolower(c); });
    for (unsigned cash : {unsigned(BCH), unsigned(XEC)}) for (unsigned net = 0; net < 3; ++net) {
        std::string prefix = std::string(cashPrefix(cash, net)) + ":";
        if (!user.compare(0, prefix.size(), prefix)) return id == cash;
    }
    // Peercoin signet shares Bitcoin's tb HRP, like its legacy test encodings.
    if (!user.compare(0, 3, "tb1")) return id == BTC || id == PPC;
    for (const char *prefix : {"bc1", "bcrt1"}) if (!user.compare(0, std::strlen(prefix), prefix)) return id == BTC;
    for (const char *prefix : {"dgb1", "dgbt1", "dgbrt1"}) if (!user.compare(0, std::strlen(prefix), prefix)) return id == DGB;
    for (const char *prefix : {"pc1", "tpc1", "pcrt1"}) if (!user.compare(0, std::strlen(prefix), prefix)) return id == PPC;
    for (const char *prefix : {"lcc1", "lcct1", "lccrt1"}) if (!user.compare(0, std::strlen(prefix), prefix)) return id == LCC;
    for (const char *prefix : {"ltc1", "tltc1", "rltc1"}) if (!user.compare(0, std::strlen(prefix), prefix)) return id == LTC;
    return valid(id); // Legacy encodings can overlap; pools may use account names.
}

// Reject known Bitcoin-only services when changing chain. Custom endpoints
// remain the operator's responsibility; Stratum V1 has no chain identifier.
// AUTO mode: allow any pool, let the pool's jobs determine the chain.
inline std::string poolHostOf(const char *endpoint) {
    std::string host = endpoint ? endpoint : "";
    auto scheme = host.find("://");
    if (scheme != std::string::npos) host.erase(0, scheme + 3);
    host = host.substr(0, host.find_first_of(":/"));
    host.erase(std::remove_if(host.begin(), host.end(), [](unsigned char c) { return std::isspace(c); }), host.end());
    std::transform(host.begin(), host.end(), host.begin(), [](unsigned char c) { return std::tolower(c); });
    if (!host.empty() && host.back() == '.') host.pop_back();
    return host;
}
// The coin of a pool known to serve a single chain, Count otherwise.
inline unsigned knownPoolCoin(const char *endpoint) {
    const std::string host = poolHostOf(endpoint);
    struct Endpoint { const char *host; Id id; };
    static const Endpoint endpoints[] = {
        {"b4c.f2pool.com", BCH}, {"bch.hmpool.io", BCH}, {"xec.hmpool.io", XEC},
        {"bch.solopool.org", BCH}, {"xec.solopool.org", XEC}, {"bsv.solopool.org", BSV},
        {"dgb.solopool.org", DGB}, {"bsv.molepool.com", BSV}, {"xec.molepool.com", XEC},
        {"peermining.org", PPC}};
    for (const auto &endpoint : endpoints) if (host == endpoint.host) return endpoint.id;
    return Count;
}
inline bool poolCompatible(unsigned id, const char *endpoint) {
    if (id == AUTO) return true;
    if (!valid(id)) return false;
    const std::string host = poolHostOf(endpoint);
    const unsigned known = knownPoolCoin(endpoint);
    if (known != Count) return id == known;
    if (id == BTC) return true;
    const char *group = publicPoolGroup(host.c_str());
    for (const char *btcOnly : {"public-pool.io", "nerdminers.org", "nerdminer.io", "ckpool.org", "ocean.xyz", "braiins.com"})
        if (!strcmp(group, btcOnly)) return false;
    return true;
}
inline const char *poolError(unsigned id, const char *host, unsigned /*protocol*/) {
    if (!valid(id)) return "Unsupported cryptocurrency";
    if (!poolCompatible(id, host)) return "Choose a pool for the selected cryptocurrency";
    return nullptr;
}

// Version rolling mask per coin: bits that may be rolled by the ASIC.
// LCC (Litecoin Cash) uses bits 16-23 for POW_TYPE which must not be rolled.
// DGB uses bits 8-11 for algorithm ID which must not be rolled.
// AUTO mode: conservative, only roll standard nVersion bits (0-7, 20-31).
inline uint32_t versionMaskForCoin(unsigned id) {
    switch (id) {
        case LCC: return 0x1fffe000u & ~0x00ff0000u;  // Exclude POW_TYPE bits 16-23
        case DGB: return 0x1fffe000u & ~0x00000f00u;  // Exclude algorithm bits 8-11
        case AUTO: return 0x1fffe000u & ~0x00ff0f00u; // Conservative: exclude both LCC POW_TYPE and DGB algo bits
        default: return 0x1fffe000u;  // BTC, BCH, BSV, XEC, PPC: standard BIP320 bits 13-31
    }
}

} // namespace coin
