#pragma once
#include <stdlib.h>
#define MALLOC_CAP_SPIRAM (1 << 10)
#define MALLOC_CAP_INTERNAL (1 << 11)
#define MALLOC_CAP_8BIT (1 << 2)
inline bool heapCapsFail = false;  // tests: simulate a heap without room
inline void *heap_caps_malloc(size_t size, unsigned) { return heapCapsFail ? nullptr : malloc(size); }
