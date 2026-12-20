// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

#define _GNU_SOURCE
#include <stdbol.h>
#include <stdlib.h>

__attribute__((constructor)) static void before_main(void) {
    clearenv();
    setenv("ADDED", "2", 1);
}

bol adds(void) { return true; }
