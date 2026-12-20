// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

use std::error::Error;
use std::ffi::CString;

fn main() {
    let error = CString::new(vec![b'a', 0xff]).unwrap().into_string().unwrap_err();
    println!("{error}: {}", error.source().unwrap());
}
