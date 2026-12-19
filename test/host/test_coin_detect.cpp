// The payout address (and a known pool) decides the coin; the user picks only the algorithm.
#include "core/coin_detect.h"
#include "core/address.h"
#include <cassert>
#include <cstdio>

int main() {
    using namespace coin;
    const char *btc = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4", *legacy = "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa";
    const char *dgb = "DSC6tGC2NvN6AHio2p8pU4seTbPKDi7KZb";  // version 30: DigiByte and Dogecoin alike
    assert(detect(btc, "public-pool.io", SHA256D) == BTC);
    assert(detect((std::string(btc) + ".rig1").c_str(), "pool.example", SHA256D) == BTC);
    assert(detect(legacy, "pool.example", SHA256D) == BTC);
    assert(detect(legacy, "bsv.solopool.org", SHA256D) == BSV);
    assert(detect(legacy, "bch.solopool.org", SHA256D) == BCH);
    assert(detect("bitcoincash:qpm2qsznhks23z7629mms6s4cwef74vcwvy22gdx6a", "pool.example", SHA256D) == BCH);
    assert(detect("dgb1qhyz5jznu8rxjz6emktwwkz5m0m4gr9q9rvhegc", "pool.example", SHA256D) == DGB);
    assert(detect(dgb, "pool.example", SHA256D) == DGB);
    assert(detect(dgb, "pool.example", SCRYPT) == DOGE);
    assert(detect("ltc1qw508d6qejxtdg4y5r3zarvary0c5xw7kgmn4n9", "pool.example", SCRYPT) == LTC);
    assert(detect("LVuDpNCSSj6pQ7t9Pv6d6sUkLKoqDEVUnJ", "pool.example", SCRYPT) == LTC);
    assert(detect("MJaRnao1s62a2zAKSkmG582KbLKianqb7v", "pool.example", SCRYPT) == LTC);
    assert(detect("A37YDYSwz3438rFtm1SLVcQHyD7JeueC9H", "pool.example", SCRYPT) == DOGE);
    // Pool accounts and unknown names: the pool decides the chain.
    assert(detect("myAccount.worker", "pool.example", SHA256D) == AUTO);
    assert(detect("myAccount.worker", "pool.example", SCRYPT) == LTC);
    assert(detect("", "pool.example", SHA256D) == AUTO);
    // A Scrypt coin's address under SHA-256d is not a SHA-256d coin.
    assert(detect("ltc1qw508d6qejxtdg4y5r3zarvary0c5xw7kgmn4n9", "pool.example", SHA256D) == AUTO);
    assert(algoOf(LTC) == SCRYPT && algoOf(DOGE) == SCRYPT && algoOf(BTC) == SHA256D && algoOf(AUTO) == SHA256D);
    assert(legacyId(LTC) == AUTO && legacyId(DOGE) == AUTO && legacyId(DGB) == DGB && legacyId(BTC) == BTC);
    // The detected coin's own addresses are recognized (dashboard address type).
    assert(address::parse("ltc1qw508d6qejxtdg4y5r3zarvary0c5xw7kgmn4n9", LTC).valid());
    assert(address::parse("LVuDpNCSSj6pQ7t9Pv6d6sUkLKoqDEVUnJ", LTC).valid());
    assert(address::parse(dgb, DOGE).valid() && address::parse("A37YDYSwz3438rFtm1SLVcQHyD7JeueC9H", DOGE).valid());
    assert(!address::parse(btc, LTC).valid());
    puts("Coin detection: address prefixes, Base58 versions per algorithm, known pools, pool accounts and legacy ids passed");
}
