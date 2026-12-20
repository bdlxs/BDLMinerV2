#include "scrypt.h"

#include <stdlib.h>
#include <string.h>

#include "sha256.h"
#include "work.h"

namespace scrypt {
namespace {

// HMAC-SHA256 with a key of at most 80 bytes and a message of at most 132.
void hmac(const uint8_t *key, size_t keyLength, const uint8_t *message, size_t length, uint8_t out[32]) {
    uint8_t k[64] = {0};
    if (keyLength > 64) sha::sha256(key, keyLength, k);
    else memcpy(k, key, keyLength);
    uint8_t buffer[64 + 132];
    for (int i = 0; i < 64; ++i) buffer[i] = k[i] ^ 0x36;
    memcpy(buffer + 64, message, length);
    uint8_t inner[32];
    sha::sha256(buffer, 64 + length, inner);
    for (int i = 0; i < 64; ++i) buffer[i] = k[i] ^ 0x5c;
    memcpy(buffer + 64, inner, 32);
    sha::sha256(buffer, 96, out);
}

// PBKDF2-HMAC-SHA256, one iteration: `blocks` 32-byte blocks of output.
void pbkdf2(const uint8_t *password, size_t passwordLength, const uint8_t *salt, size_t saltLength,
            uint8_t *out, int blocks) {
    uint8_t message[132];
    memcpy(message, salt, saltLength);
    for (int i = 1; i <= blocks; ++i) {
        message[saltLength] = 0; message[saltLength + 1] = 0; message[saltLength + 2] = 0;
        message[saltLength + 3] = uint8_t(i);
        hmac(password, passwordLength, message, saltLength + 4, out + 32 * (i - 1));
    }
}

inline uint32_t rotl(uint32_t x, int n) { return (x << n) | (x >> (32 - n)); }

void salsa8(uint32_t b[16]) {
    uint32_t x[16];
    memcpy(x, b, sizeof(x));
    for (int i = 0; i < 8; i += 2) {
        x[4] ^= rotl(x[0] + x[12], 7);   x[8] ^= rotl(x[4] + x[0], 9);
        x[12] ^= rotl(x[8] + x[4], 13);  x[0] ^= rotl(x[12] + x[8], 18);
        x[9] ^= rotl(x[5] + x[1], 7);    x[13] ^= rotl(x[9] + x[5], 9);
        x[1] ^= rotl(x[13] + x[9], 13);  x[5] ^= rotl(x[1] + x[13], 18);
        x[14] ^= rotl(x[10] + x[6], 7);  x[2] ^= rotl(x[14] + x[10], 9);
        x[6] ^= rotl(x[2] + x[14], 13);  x[10] ^= rotl(x[6] + x[2], 18);
        x[3] ^= rotl(x[15] + x[11], 7);  x[7] ^= rotl(x[3] + x[15], 9);
        x[11] ^= rotl(x[7] + x[3], 13);  x[15] ^= rotl(x[11] + x[7], 18);
        x[1] ^= rotl(x[0] + x[3], 7);    x[2] ^= rotl(x[1] + x[0], 9);
        x[3] ^= rotl(x[2] + x[1], 13);   x[0] ^= rotl(x[3] + x[2], 18);
        x[6] ^= rotl(x[5] + x[4], 7);    x[7] ^= rotl(x[6] + x[5], 9);
        x[4] ^= rotl(x[7] + x[6], 13);   x[5] ^= rotl(x[4] + x[7], 18);
        x[11] ^= rotl(x[10] + x[9], 7);  x[8] ^= rotl(x[11] + x[10], 9);
        x[9] ^= rotl(x[8] + x[11], 13);  x[10] ^= rotl(x[9] + x[8], 18);
        x[12] ^= rotl(x[15] + x[14], 7); x[13] ^= rotl(x[12] + x[15], 9);
        x[14] ^= rotl(x[13] + x[12], 13); x[15] ^= rotl(x[14] + x[13], 18);
    }
    for (int i = 0; i < 16; ++i) b[i] += x[i];
}

// BlockMix with r = 1, in place on 32 words.
void blockMix(uint32_t b[32]) {
    for (int i = 0; i < 16; ++i) b[i] ^= b[16 + i];
    salsa8(b);
    for (int i = 0; i < 16; ++i) b[16 + i] ^= b[i];
    salsa8(b + 16);
}

}  // namespace

void hash(const uint8_t header[80], uint8_t out[32], uint8_t *scratch) {
    hash(header, out, scratch, scratch + kScratchBytes / 2);
}

void hash(const uint8_t header[80], uint8_t out[32], uint8_t *low, uint8_t *high) {
    uint8_t bytes[128];
    pbkdf2(header, 80, header, 80, bytes, 4);
    uint32_t x[32];
    for (int i = 0; i < 32; ++i)
        x[i] = uint32_t(bytes[4 * i]) | uint32_t(bytes[4 * i + 1]) << 8 | uint32_t(bytes[4 * i + 2]) << 16 |
               uint32_t(bytes[4 * i + 3]) << 24;
    uint32_t *halves[2] = {reinterpret_cast<uint32_t *>(low), reinterpret_cast<uint32_t *>(high)};
    auto row = [&](unsigned i) { return halves[i >> 9] + 32 * (i & 511); };  // 512 rows of 128 bytes per half
    for (unsigned i = 0; i < 1024; ++i) {
        memcpy(row(i), x, sizeof(x));
        blockMix(x);
    }
    for (int i = 0; i < 1024; ++i) {
        const uint32_t *v = row(x[16] & 1023);
        for (int k = 0; k < 32; ++k) x[k] ^= v[k];
        blockMix(x);
    }
    for (int i = 0; i < 32; ++i) {
        bytes[4 * i] = uint8_t(x[i]); bytes[4 * i + 1] = uint8_t(x[i] >> 8);
        bytes[4 * i + 2] = uint8_t(x[i] >> 16); bytes[4 * i + 3] = uint8_t(x[i] >> 24);
    }
    pbkdf2(header, 80, bytes, 128, out, 1);
}

double difficulty(const uint8_t hash[32]) { return work::hashDifficulty(hash) / 65536.0; }

bool Engine::begin(void *(*alloc)(size_t)) {
    end();
    if (!alloc) return false;
    low = static_cast<uint8_t *>(alloc(kScratchBytes / 2));
    high = low ? static_cast<uint8_t *>(alloc(kScratchBytes / 2)) : nullptr;
    if (!high) end();
    return high != nullptr;
}

void Engine::end() {
    free(low);
    free(high);
    low = high = nullptr;
}

}  // namespace scrypt
