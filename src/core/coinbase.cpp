#include "coinbase.h"

#include <algorithm>

#include "address.h"

namespace coinbase {
namespace {

struct Reader {
    const std::vector<uint8_t> &b;
    size_t p = 0;
    bool ok = true;
    bool need(size_t n) {
        if (!ok || n > b.size() - p) ok = false;
        return ok;
    }
    uint64_t number(size_t n) {
        if (!need(n)) return 0;
        uint64_t v = 0;
        for (size_t i = 0; i < n; ++i) v |= uint64_t(b[p++]) << (8 * i);
        return v;
    }
    uint64_t varint() {
        uint64_t first = number(1);
        return first < 0xfd ? first : number(first == 0xfd ? 2 : first == 0xfe ? 4 : 8);
    }
    const uint8_t *bytes(uint64_t n) {
        if (n > b.size() || !need(size_t(n))) return nullptr;
        const uint8_t *start = b.data() + p;
        p += size_t(n);
        return start;
    }
};

const char *kindOf(const uint8_t *s, size_t n) {
    if (n && s[0] == 0x6a) return "OP_RETURN";
    if (n == 25 && s[0] == 0x76 && s[1] == 0xa9) return "P2PKH";
    if (n == 23 && s[0] == 0xa9) return "P2SH";
    if (n == 22 && s[0] == 0) return "P2WPKH";
    if (n == 34 && s[0] == 0) return "P2WSH";
    if (n == 34 && s[0] == 0x51) return "P2TR";
    return "other";
}

// Runs of 3+ printable characters, after the BIP34 height push.
std::string tagOf(const uint8_t *s, size_t n) {
    size_t i = n && s[0] >= 1 && s[0] <= 8 ? 1 + s[0] : 0;
    std::string tag, run;
    auto flush = [&]() {
        if (run.size() >= 3) tag += (tag.empty() ? "" : " ") + run;
        run.clear();
    };
    for (; i < n; ++i) {
        if (s[i] >= 0x20 && s[i] < 0x7f) run += char(s[i]);
        else flush();
    }
    flush();
    if (tag.size() > 64) tag.resize(64);
    return tag;
}

}  // namespace

bool decode(const work::Job &job, unsigned selectedCoin, const std::string &user, Decoded &out, size_t maxOutputs) {
    out = Decoded();
    if (job.extranonce2Size < 0 || job.extranonce2Size > 32) return false;
    std::vector<uint8_t> tx(job.coinb1);
    tx.insert(tx.end(), job.extranonce1.begin(), job.extranonce1.end());
    tx.insert(tx.end(), size_t(job.extranonce2Size), 0);
    tx.insert(tx.end(), job.coinb2.begin(), job.coinb2.end());

    Reader r{tx};
    const uint32_t version = uint32_t(r.number(4));
    // Peercoin transactions before version 3 carry nTime after nVersion.
    if (selectedCoin == coin::PPC && int32_t(version) < 3) r.number(4);
    if (r.need(2) && tx[r.p] == 0 && tx[r.p + 1] == 1) r.p += 2;  // SegWit marker and flag
    if (r.varint() != 1 || !r.bytes(36)) return false;            // exactly one input, null prevout
    const uint64_t scriptLength = r.varint();
    const uint8_t *script = r.bytes(scriptLength);
    if (!script) return false;
    r.number(4);  // sequence
    const uint64_t count = r.varint();
    if (!r.ok || count == 0 || count > tx.size() / 9) return false;  // each output takes >= 9 bytes

    std::vector<uint8_t> mine;
    const bool known = !user.empty() && address::scriptPubKey(user, selectedCoin, mine);
    for (uint64_t i = 0; i < count; ++i) {
        const uint64_t value = r.number(8);
        const uint64_t length = r.varint();
        const uint8_t *pk = r.bytes(length);
        if (!pk) return false;
        const bool paying = known && length == mine.size() && std::equal(mine.begin(), mine.end(), pk);
        out.total += value;
        out.paysMe |= paying && value > 0;
        if (out.outputs.size() < maxOutputs) {
            Output o;
            o.value = value;
            o.kind = kindOf(pk, size_t(length));
            o.address = address::encode(pk, size_t(length), selectedCoin);
            o.mine = paying;
            out.outputs.push_back(o);
        }
    }
    if (r.number(4), !r.ok) return false;  // locktime
    out.outputCount = size_t(count);
    out.height = job.blockHeight(selectedCoin);
    out.tag = tagOf(script, size_t(scriptLength));
    return true;
}

}  // namespace coinbase
