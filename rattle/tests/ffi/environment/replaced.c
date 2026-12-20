// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

#define _GNU_SOURCE
#include <stdbool.h>
#include <stdlib.h>

__attribute__((constructor)) static void before_main(void) {
    clearenv();
    setenv("ADDED", "2", 1);
}

bool adds(void) { return true; }
