#!/usr/bin/env -S run "/*
// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

//! This file starts with a byte order mark and a `#!` line, and neither is read as code.

fn main() {
    assert_eq!(line!(), 8);
}
