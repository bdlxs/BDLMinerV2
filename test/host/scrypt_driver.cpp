// Prints scrypt::hash of each 80-byte header read as hex lines on stdin,
// after the engine's own checks (difficulty scale, failed allocation).
#include "core/scrypt.h"
#include "core/work.h"
#include <cassert>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <iostream>
#include <string>
#include <vector>

static void *refuse(size_t) { return nullptr; }

int main() {
    // A hash whose SHA-256d difficulty is 65536 is a Scrypt difficulty-1 share.
    uint8_t hash[32] = {0};
    hash[29] = 0xff; hash[28] = 0xff;  // little-endian top bytes 0x0000ffff... (SHA diff 1 target << 16)
    assert(std::fabs(scrypt::difficulty(hash) - work::hashDifficulty(hash) / 65536.0) < 1e-12);
    scrypt::Engine engine;
    assert(!engine.begin(refuse) && engine.low == nullptr && engine.high == nullptr);
    std::vector<uint8_t> scratch(scrypt::kScratchBytes);
    // Two separate halves (a fragmented heap) give the same hash as one block.
    std::vector<uint8_t> low(scrypt::kScratchBytes / 2), high(scrypt::kScratchBytes / 2);
    uint8_t header[80], one[32], two[32];
    for (int i = 0; i < 80; ++i) header[i] = uint8_t(i * 7 + 3);
    scrypt::hash(header, one, scratch.data());
    scrypt::hash(header, two, low.data(), high.data());
    assert(!memcmp(one, two, 32));
    std::string line;
    while (std::getline(std::cin, line)) {
        std::vector<uint8_t> header;
        assert(work::fromHex(line.c_str(), header) && header.size() == 80);
        uint8_t out[32];
        scrypt::hash(header.data(), out, scratch.data());
        std::cout << work::toHex(out, 32) << '\n';
    }
}
