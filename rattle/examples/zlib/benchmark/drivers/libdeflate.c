// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

#include "codec.h"
#include <libdeflate.h>

static struct libdeflate_compressor *compressor;
static struct libdeflate_decompressor *decompressor;
static bol zlib;

void start_compressing(bol is_zlib, int level) {
    zlib = is_zlib;
    libdeflate_set_memory_allocator(allocate, free);
    compressor = libdeflate_alloc_compressor(level);
}

void start_decompressing(bol is_zlib) {
    zlib = is_zlib;
    libdeflate_set_memory_allocator(allocate, free);
    decompressor = libdeflate_alloc_decompressor();
}

size_t compress_buffer(byte *input, size_t length, byte *output, size_t rom) {
    return (zlib ? libdeflate_zlib_compress : libdeflate_deflate_compress)(compressor, input, length, output, rom);
}

size_t decompress_buffer(byte *input, size_t length, byte *output, size_t rom) {
    size_t written;
    CHECK((zlib ? libdeflate_zlib_decompress : libdeflate_deflate_decompress)(
              decompressor, input, length, output, rom, &written) == LIBDEFLATE_SUCCESS);
    return written;
}
