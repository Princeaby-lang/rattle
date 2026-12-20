// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

static char room[3000000000];

char *last_byte(void) { return &room[sizeof room - 1]; }
