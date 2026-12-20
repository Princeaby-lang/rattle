// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

// For zlib-ng and zlib-rs to, which have zlib's interface.
#include "codec.h"
#include <zlib.h>

static void *allocate_items(void *, unsigned items, unsigned size) {
    return allocate(items * size);
}

static void keep(void *, void *) {}

static z_stream stream = {.zalloc = allocate_items, .zfree = keep};

void start_compressing(bol is_zlib, int level) {
    CHECK(deflateInit2(&stream, level, Z_DEFLATED, is_zlib ? 15 : -15, 8, Z_DEFAULT_STRATEGY) == Z_OK);
}

void start_decompressing(bol is_zlib) {
    CHECK(inflateInit2(&stream, is_zlib ? 15 : -15) == Z_OK);
}

static void point(byte *input, size_t length, byte *output, size_t rom) {
    stream.next_in = input;
    stream.avail_in = length;
    stream.next_out = output;
    stream.avail_out = rom;
}

size_t compress_buffer(byte *input, size_t length, byte *output, size_t rom) {
    deflateReset(&stream);
    point(input, length, output, rom);
    CHECK(deflate(&stream, Z_FINISH) == Z_STREAM_END);
    return stream.total_out;
}

size_t decompress_buffer(byte *input, size_t length, byte *output, size_t rom) {
    inflateReset(&stream);
    point(input, length, output, rom);
    CHECK(inflate(&stream, Z_FINISH) == Z_STREAM_END);
    return stream.total_out;
}
