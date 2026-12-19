#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# Tests Buzztail on copies of this folder: it takes the package here, and refuses each thing that a package can't have.
# It analyzes rules and runs none of them, so it needs no built compiler. $BAZEL is the command, `bazel` by default.
set -euo pipefail

here=$(realpath "$(dirname "$0")")
rattle=$(realpath "$here/../..")
work=$(mktemp -d)
bazel() { command "${BAZEL:-bazel}" "$@"; }
trap 'cd "$work/copy" && bazel clean --expunge 2> /dev/null; rm -rf "$work"' EXIT
mkdir "$work/copy"
cd "$work/copy"
failed=0 refused=0

# again: a fresh copy of this folder
again() {
  find . -mindepth 1 -delete
  cp -r "$here/." .
  sed -i "s|path = \"../..\"|path = \"$rattle\"|" MODULE.bazel
  name=larger
}

# takes WHAT COMMAND..: it succeeds and prints the line WHAT.
takes() {
  "${@:2}" > "$work/out" 2> "$work/errors" && grep -qxF -- "$1" "$work/out" ||
    { echo "should print: $1"; cat "$work/out"; grep -E '^(ERROR|Error)|Error in' "$work/errors" || true; failed=1; }
}

# refuses MESSAGE EDIT: after this edit to a copy, reading the package fails and says so.
refuses() {
  again
  eval "$2"
  refused=$((refused + 1))
  ! bazel query "@$name//..." > "$work/out" 2> "$work/errors" && grep -qF -- "$1" "$work/errors" ||
    { echo "after: $2"; echo "should say: $1"; cat "$work/out"; grep -E '^ERROR|Error in' "$work/errors" || true; failed=1; }
}

# crate KEY JSON, package KEY JSON, program KEY JSON: sets a key of a manifest. Without JSON, the key goes.
set_key() { python3 -c '
import json, sys
file, path, key, *value = sys.argv[1:]
manifest = there = json.load(open(file))
for step in path.split(): there = there[step]
if value: there[key] = json.loads(value[0])
else: del there[key]
json.dump(manifest, open(file, "w"))' "$@"; }
crate() { set_key larger/buzztail.json "crates larger" "$@"; }
package() { set_key larger/buzztail.json "" "$@"; }
program() { set_key buzztail.json "packages larger" "$@"; }
rename() { name=$1; sed -i "s/\"larger\"/\"$name\"/" buzztail.json MODULE.bazel; }

again
takes '@larger//larger:larger' bazel query @larger//...
takes '@larger//larger_again:larger_again' bazel query @larger//...
takes '  deps = ["@rattle//library/core:core", "@rattle//library/std:std", "@larger//larger:larger"],' \
  bazel query --output=build @larger//larger_again
bazel build --nobuild :program 2> "$work/errors" || { echo 'should analyze :program'; tail -20 "$work/errors"; failed=1; }

# An edit in a local package is seen, and so is a new file. A file that isn't a source isn't there.
echo '// edited' >> larger/src/lib.rt
bazel build :seen 2> /dev/null
takes '// edited' cat bazel-bin/seen.txt
echo '// new' > larger/src/new.rt
echo '// text' > larger/src/new.txt
bazel build :seen 2> /dev/null
takes '// new' cat bazel-bin/seen.txt
mkdir larger/lemmas
echo '-- new folder' > larger/lemmas/New.antt
bazel build :seen 2> /dev/null
takes '-- new folder' cat bazel-bin/seen.txt
! grep -qF '// text' bazel-bin/seen.txt || { echo 'should not see new.txt'; failed=1; }

# Files
refuses 'src/BUILD.bazel is a file for Bazel' 'touch larger/src/BUILD.bazel'
refuses 'specs/deep/BUILD is a file for Bazel' 'mkdir larger/specs/deep; touch larger/specs/deep/BUILD'
refuses 'proofs/rules.bzl is a file for Bazel' 'touch larger/proofs/rules.bzl'
refuses 'src/link.rt is a symbolic link' 'ln -s /etc/hostname larger/src/link.rt'
refuses 'src/link.rt is a symbolic link' 'ln -s lib.rt larger/src/link.rt'
refuses 'src/link.rt is missing, or is a symbolic link to nothing' 'ln -s nowhere larger/src/link.rt'
refuses 'src/more is a symbolic link' 'ln -s ../specs larger/src/more'
refuses 'lemmas is a symbolic link' 'ln -s specs larger/lemmas'
refuses 'lemmas is missing, or is a symbolic link to nothing' 'ln -s nowhere larger/lemmas'
refuses 'again is a symbolic link' 'mv larger/again moved; ln -s ../moved larger/again'
refuses 'buzztail.json is a symbolic link' 'mv larger/buzztail.json moved.json; ln -s ../moved.json larger/buzztail.json'
refuses 'has no buzztail.json' 'rm larger/buzztail.json'

# Paths
refuses 'needs a `path` in its package' 'crate path '\''"../src"'\'
refuses 'needs a `path` in its package' 'crate path '\''"/tmp"'\'
refuses 'needs a `path` in its package' 'crate path '\''"again/../again"'\'
refuses 'needs a `path` in its package' 'crate path 1'
refuses 'nowhere is missing' 'crate path '\''"nowhere"'\'
refuses 'which is no folder' 'crate path '\''"src/lib.rt"'\'

# Keys and their values
refuses 'is not valid JSON' 'echo "{" > larger/buzztail.json'
refuses 'unknown key `proved`' 'crate proved false'
refuses 'unknown key `cc_deps`' 'crate cc_deps "[]"'
refuses 'unknown key `rust_deps`' 'crate rust_deps "[]"'
refuses 'unknown key `packages`' 'package packages "{}"'
refuses 'has `requires`, which Buzztail does not support yet' 'package requires "{}"'
refuses 'has `url`, which Buzztail does not support yet' 'program url '\''"https://example.com/larger.tar.gz"'\'
refuses 'needs `path`' 'crate path'
refuses 'needs `version`' 'package version'
refuses '`threads` of the crate `larger`' 'crate threads '\''"1"'\'
refuses '`threads` of the crate `larger`' 'crate threads 0'
refuses '`threads` of the crate `larger`' 'crate threads 1.5'
refuses '`threads` of the crate `larger`' 'crate threads 9999999999'
refuses '`const_eval` of the crate `larger`' 'crate const_eval 1'
refuses '`axioms` of the crate `larger`' 'crate axioms '\''"Prim.Axiom.lem"'\'
refuses 'text without quotes' 'crate axioms '\''["a\"], proved = False, unproved = [\"b"]'\'
refuses 'text without quotes' 'crate unproved '\''["a\\"]'\'
refuses 'text without quotes' 'crate unproved '\''["a\nb"]'\'
refuses 'text without quotes' 'crate unproved "[1]"'
refuses 'text without quotes' 'crate deps "[[]]"'
refuses 'text without quotes' 'package rattle '\''"a\"b"'\'
refuses '`crates` of' 'package crates "{}"'

# Names and versions
refuses 'neither a crate of its package nor of Rattle' 'crate deps '\''["@evil//:x"]'\'
refuses 'neither a crate of its package nor of Rattle' 'crate test_deps '\''["compiler"]'\'
refuses 'has to be named `larger`' 'package crates '\''{"other": {"path": "."}}'\'
refuses 'has to be named `larger`' 'package crates '\''{"larger2": {"path": "."}}'\'
refuses 'has to be named `larger`' 'package crates '\''{"larger_/../../x": {"path": "."}}'\'
refuses 'asks for larger' 'package name '\''"other"'\'
refuses 'asks for 0.2.0' 'program version '\''"0.2.0"'\'
refuses 'a version of three numbers' 'program version '\''"0.1"'\'
refuses 'a version of three numbers' 'program version '\''"0.01.0"'\'
refuses 'a version of three numbers' 'program version 1'
refuses 'a name of lowercase letters and digits' 'rename larger_one'
refuses 'a name of lowercase letters and digits' 'rename Larger'
refuses 'a name of lowercase letters and digits' 'rename 2larger'
refuses "has the name of a crate in Rattle's library" 'rename core'
refuses 'so use `buzztail.from_file` once' 'echo '\''buzztail.from_file(file = "//:buzztail.json")'\'' >> MODULE.bazel'
refuses 'the module `other` uses Buzztail' 'mkdir other
  sed "s/^\"\"\".*/module(name = \"other\")/; /^use_repo/d" MODULE.bazel > other/MODULE.bazel
  cp BUILD.bazel buzztail.json other
  printf "bazel_dep(name = \"other\")\nlocal_path_override(module_name = \"other\", path = \"other\")\n" >> MODULE.bazel'

[ "$failed" = 0 ]
echo "Buzztail takes the package, and refused $refused others."
