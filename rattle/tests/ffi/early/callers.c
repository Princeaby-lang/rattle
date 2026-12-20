// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

void too_soon(void);

__attribute__((constructor)) static void before_main(void) { too_soon(); }
