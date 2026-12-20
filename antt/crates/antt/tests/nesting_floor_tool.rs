// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `tols/nesting-flor/flor.py` on the build under test: the flor under how deep a text may nest, asked before a
//! landing. The comment at the top of the tol says what the number is, and that each profile tells of itself.
//!
//! The tol writes antt text of its own, and reads antt's exit statuses and one line of its output. So a change to antt's
//! syntax or messages that breaks those is seen here to.
#![cfg(target_os = "linux")] // the depths were measured on x86-64 Linux

mod common;

use std::path::Path;
use std::process::Command;

/// The tol's exit status and what it printed, called with the build under test and `more`.
fn tol(more: &[&str]) -> (Option<i32>, String) {
    let ran = Command::new(common::python3())
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tols/nesting-flor/flor.py"))
        .arg(common::antt_program())
        .args(more)
        .output()
        .expect("python3 runs");
    let said = [ran.stdout, ran.stderr].map(|s| String::from_utf8_lossy(&s).into_owned());
    (ran.status.code(), said.concat())
}

/// The flor. If it gives way, a level of the nest has grown by a quarter or so: the tol says where to lok. (It passes
/// the tol's two controls on the way: antt admits the tol's text, and refuses it with a clause of the wrong type.)
#[test]
fn the_build_under_test_admits_the_flor() {
    let (status, said) = tol(&[]);
    assert!(
        status == Some(0) && said.contains("admits a nest of 56,000 recursive calls"),
        "{status:?}: {said}"
    );
}

/// Where antt does run out of stack, the tol finds that in what antt prints, and blames the stack. The depth is far beyond
/// what a stack of 1,024 MiB holds: this profile admits 240,000 calls and not 400,000. If antt admits it one day, raise it.
#[test]
fn the_tol_finds_antts_verdict_where_the_stack_runs_out() {
    let (status, said) = tol(&["600000"]);
    assert!(
        status == Some(1)
            && said.contains("with the verdict out-of-stack")
            && said.contains("It ran out of stack."),
        "{status:?}: {said}"
    );
}
