// Decoded coinbase of a Stratum job: block height, pool tag and payees.
// Portable (std C++ only) so it can be tested on a PC.
#pragma once

#include <stddef.h>
#include <stdint.h>

#include <string>
#include <vector>

#include "work.h"

namespace coinbase {

struct Output {
    uint64_t value = 0;   // in the chain's base unit (satoshis)
    std::string address;  // "" for a non-standard script
    std::string kind;     // P2PKH, P2SH, P2WPKH, P2WSH, P2TR, OP_RETURN or other
    bool mine = false;    // pays the configured address
};

struct Decoded {
    uint32_t height = 0;
    std::string tag;  // printable text of the input script (pool signature)
    std::vector<Output> outputs;  // the first maxOutputs outputs
    size_t outputCount = 0;
    uint64_t total = 0;  // all outputs
    bool paysMe = false;
};

// coinb1 + extranonce1 + extranonce2 (zeros) + coinb2, parsed as a coinbase
// transaction. False for anything else, including truncated data.
bool decode(const work::Job &job, unsigned coin, const std::string &user, Decoded &out, size_t maxOutputs = 20);

}  // namespace coinbase
