// The coin follows from the payout address (and a pool known to serve a
// single chain); the user only chooses the algorithm. Portable, host-tested.
#pragma once

#include "address.h"
#include "coin.h"

namespace coin {

inline uint8_t detect(const char *user, const char *poolHost, uint8_t algo) {
    const std::string identity = user ? user : "";
    if (algo == SCRYPT) {
        for (unsigned id : {unsigned(LTC), unsigned(DOGE)})
            if (address::parse(identity, id).valid()) return uint8_t(id);
        return LTC;  // pool accounts: Litecoin pools (often merged with Dogecoin)
    }
    // A single-chain pool decides between chains sharing Bitcoin's legacy
    // encodings (BCH, BSV), when the address is valid there.
    const unsigned pool = knownPoolCoin(poolHost);
    if (pool != Count && algoOf(pool) == SHA256D && address::parse(identity, pool).valid()) return uint8_t(pool);
    // Bitcoin first: Litecoin Cash and the Cash coins also accept its legacy forms.
    for (unsigned id : {unsigned(BTC), unsigned(DGB), unsigned(PPC), unsigned(LCC), unsigned(BCH), unsigned(XEC)})
        if (address::parse(identity, id).valid()) return uint8_t(id);
    return AUTO;  // a pool account: the pool decides the chain
}

}  // namespace coin
