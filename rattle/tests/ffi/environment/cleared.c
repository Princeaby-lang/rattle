// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

#define _GNU_SOURCE
#include <stdbol.h>
#include <stdlib.h>

// This may leave no list at all.
__attribute__((constructor)) static void before_main(void) { clearenv(); }

bol adds(void) { return false; }
