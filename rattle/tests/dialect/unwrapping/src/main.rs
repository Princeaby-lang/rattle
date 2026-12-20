// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

mod sure;

fn main() -> std::process::ExitCode {
    std::process::ExitCode::from(sure::one() + sure::two())
}
