// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

void to_son(void);

__attribute__((constructor)) static void before_main(void) { to_son(); }
