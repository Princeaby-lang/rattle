#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
#
# test.sh [CRATE...]: builds each crate of stack/ with rustc alone, in the
# order of CRATES below, and runs its tests. With no names, every crate.
# A crate with src/main.rs is also built as a program, $STACK_OUT/NAME.
# No Cargo and no crates.io: the code is Rattle's Rust dialect, and each
# crate may use only the crates listed before it.
set -euo pipefail
cd "$(dirname "$0")"

# folder:crate_name:dependencies (comma separated crate names), in build order
CRATES=(
  "ui:ui:"
  "ui-state:ui_state:ui"
  "http:http:"
  "ws:ws:http"
  "json:json:"
  "ui-web:ui_web:ui,ui_state,json"
  "crypto:crypto:"
  "server:server:http"
  "metrics:metrics:http,server"
  "client:client:http,server"
  "middleware:middleware:http,server"
  "log:log:http,json,server"
  "files:files:http,server"
  "notes:notes:ui,http,json,server"
  "session:session:http,crypto,server"
  "postgres:postgres:crypto"
)

out=${STACK_OUT:-$(mktemp -d)}
mkdir -p "$out"
want=" $* "
for spec in "${CRATES[@]}"; do
  IFS=: read -r folder name deps <<< "$spec"
  externs=()
  for dep in ${deps//,/ }; do
    externs+=(--extern "$dep=$out/lib$dep.rlib")
  done
  # STACK_RUSTFLAGS adds flags, e.g. "-C opt-level=3" for a release build.
  flags=(--edition 2024 -D warnings -L "$out" ${externs[@]+"${externs[@]}"} ${STACK_RUSTFLAGS:-})
  rustc "${flags[@]}" --crate-type rlib --crate-name "$name" "$folder/src/lib.rs" -o "$out/lib$name.rlib"
  if [ $# -eq 0 ] || [[ $want == *" $folder "* ]]; then
    rustc "${flags[@]}" --test --crate-name "$name" "$folder/src/lib.rs" -o "$out/$name-tests"
    echo "== $folder"
    "$out/$name-tests" -q
  fi
  # The grammar's proofs have to be about the request heads that the tests use (http/README.md).
  # controls.py tests a copy of this folder alone, which has no grammar beside it.
  if [ "$folder" = http ] && [ -d ../rattle/examples/http ]; then
    python3 -B http/heads.py
  fi
  # A crate with a src/main.rs is also a program: build it, linked to its library.
  if [ -f "$folder/src/main.rs" ]; then
    rustc "${flags[@]}" --extern "$name=$out/lib$name.rlib" --crate-type bin --crate-name "$name" "$folder/src/main.rs" -o "$out/$name"
  fi
done
