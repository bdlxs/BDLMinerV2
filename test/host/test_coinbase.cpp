// Coinbase decoding and address encoding (dashboard "Current job" card).
#include "core/address.h"
#include "core/coinbase.h"
#include "core/work.h"
#include <cassert>
#include <cstdio>
#include <string>
#include <vector>

static std::vector<uint8_t> hex(const char *s) {
    std::vector<uint8_t> out;
    assert(work::fromHex(s, out));
    return out;
}
static void append(std::vector<uint8_t> &a, const std::vector<uint8_t> &b) { a.insert(a.end(), b.begin(), b.end()); }

static const char *kP2wpkh = "0014751e76e8199196d454941c45d1b3a323f1433bd6";
static const char *kP2wpkhAddress = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4";

// version | 1 input | scriptSig = height 100000, "/BDL test/", extranonce1 (4), extranonce2 (4)
// | sequence | 2 outputs (312500000 sat P2WPKH, OP_RETURN witness commitment) | locktime
static work::Job sampleJob() {
    work::Job job;
    job.coinb1 = hex("01000000" "01" "0000000000000000000000000000000000000000000000000000000000000000" "ffffffff"
                     "17" "03a08601" "0a2f42444c20746573742f");
    job.extranonce1 = hex("01020304");
    job.extranonce2Size = 4;
    std::vector<uint8_t> rest = hex("ffffffff" "02" "205fa01200000000" "16");
    append(rest, hex(kP2wpkh));
    append(rest, hex("0000000000000000" "26" "6a24aa21a9ed"
                     "0000000000000000000000000000000000000000000000000000000000000000" "00000000"));
    job.coinb2 = rest;
    return job;
}

static void testEncode() {
    auto wpkh = hex(kP2wpkh);
    assert(address::encode(wpkh.data(), wpkh.size(), coin::BTC) == kP2wpkhAddress);
    auto pkh = hex("76a91462e907b15cbf27d5425399ebf6f0fb50ebb88f1888ac");
    assert(address::encode(pkh.data(), pkh.size(), coin::BTC) == "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa");
    auto tr = hex("512079be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798");
    assert(address::encode(tr.data(), tr.size(), coin::BTC) == "bc1p0xlxvlhemja6c4dqv22uapctqupfhlxm9h8z3k2e72q4k9hcz7vqzk5jj0");
    auto op = hex("6a0401020304");
    assert(address::encode(op.data(), op.size(), coin::BTC).empty());

    std::vector<uint8_t> script;
    assert(address::scriptPubKey(std::string(kP2wpkhAddress) + ".rig1", coin::BTC, script) && script == wpkh);
    assert(address::scriptPubKey("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa", coin::BTC, script) && script == pkh);
    assert(!address::scriptPubKey("myPoolAccount.rig1", coin::BTC, script));
    // Round trip through the same coin's parameters.
    assert(address::scriptPubKey(address::encode(tr.data(), tr.size(), coin::BTC), coin::BTC, script) && script == tr);
}

static void testDecode() {
    work::Job job = sampleJob();
    coinbase::Decoded d;
    assert(coinbase::decode(job, coin::BTC, std::string(kP2wpkhAddress) + ".rig1", d));
    assert(d.height == 100000);
    assert(d.tag == "/BDL test/");
    assert(d.outputCount == 2 && d.outputs.size() == 2);
    assert(d.outputs[0].value == 312500000 && d.outputs[0].kind == "P2WPKH");
    assert(d.outputs[0].address == kP2wpkhAddress && d.outputs[0].mine && d.paysMe);
    assert(d.outputs[1].kind == "OP_RETURN" && d.outputs[1].address.empty() && !d.outputs[1].mine);
    assert(d.total == 312500000);

    coinbase::Decoded pool;
    assert(coinbase::decode(job, coin::BTC, "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa", pool) && !pool.paysMe);
    coinbase::Decoded limited;
    assert(coinbase::decode(job, coin::BTC, "", limited, 1) && limited.outputs.size() == 1 && limited.outputCount == 2 &&
           limited.total == 312500000);
}

static void testMalformed() {
    work::Job job = sampleJob();
    std::vector<uint8_t> full = job.coinb1;
    append(full, job.extranonce1);
    full.insert(full.end(), job.extranonce2Size, 0);
    append(full, job.coinb2);
    for (size_t n = 0; n < full.size(); ++n) {
        work::Job cut;
        cut.coinb1.assign(full.begin(), full.begin() + n);
        cut.extranonce2Size = 0;
        coinbase::Decoded d;
        assert(!coinbase::decode(cut, coin::BTC, "", d));
    }
    // An output count far beyond the bytes present.
    work::Job huge = sampleJob();
    huge.coinb2 = hex("ffffffff" "fdffff" "205fa01200000000");
    coinbase::Decoded d;
    assert(!coinbase::decode(huge, coin::BTC, "", d));
    // Two inputs: not a coinbase.
    work::Job two = sampleJob();
    two.coinb1[4] = 2;
    assert(!coinbase::decode(two, coin::BTC, "", d));
}

int main() {
    testEncode();
    testDecode();
    testMalformed();
    puts("Coinbase: address encoding (Base58, bech32, bech32m), outputs, pool tag, payout detection and truncated input passed");
}
