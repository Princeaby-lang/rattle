// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

macro_rules! here {
    () => { column!() };
}

fn main() {
    let column = column!();
    println!("{} {}", column, column!());
    println!("é→ {}", here!());
    let ("é", wide) = ("é", std::column!()) else { return };
    println!("{wide} {}", line!());
    println!(
        "{}",
            ::core::column!()
    );
}
