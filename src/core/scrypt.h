// Scrypt proof of work (Litecoin, Dogecoin): scrypt(N=1024, r=1, p=1) of the
// 80-byte header, the header being both password and salt. Software only.
// Portable (std C++ only) so it can be tested on a PC.
#pragma once

#include <stddef.h>
#include <stdint.h>

namespace scrypt {

constexpr size_t kScratchBytes = 128 * 1024;  // N * 128 * r

// `scratch`: kScratchBytes, 4-byte aligned. No allocation.
void hash(const uint8_t header[80], uint8_t out[32], uint8_t *scratch);
// The same with the scratch area in two halves of kScratchBytes / 2 each.
void hash(const uint8_t header[80], uint8_t out[32], uint8_t *low, uint8_t *high);

// Scrypt pools count difficulty against 0x0000ffff * 2^208, 65536 times the
// SHA-256d difficulty-1 target.
double difficulty(const uint8_t hash[32]);

// Owns the scratch area of one mining task: two 64 KiB halves, so that a
// fragmented heap without one free 128 KiB block can still mine.
struct Engine {
    uint8_t *low = nullptr, *high = nullptr;
    bool begin(void *(*alloc)(size_t));
    void end();
};

}  // namespace scrypt
