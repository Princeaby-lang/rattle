# Rattle in your editor

`rattle.tmLanguage.json` is a TextMate grammar for `.rt` files, and
`language-configuration.json` gives VS Code its comments, brackets and
folding markers. AnTT already has both a TextMate grammar and a
tree-sitter grammar under `antt/editors/`; this is the Rattle half, so a
crate's `src/`, `specs/` and `proofs/` can all be highlighted at once.

Beyond Rust's syntax, the grammar knows Rattle's own:

- contract clauses — `requires`, `ensures`, `panics_only_if`, `total_if`,
  `ghost` and `prove!` — and the names inside them, `result`, `specs.`,
  `types.` and the `.now` / `.old` / `.new` of a reference;
- the attributes that carry claims, `#[total]`, `#[never_panics]`,
  `#[partial]` and `#[unconfined]`, and the crate marks `#![dialect(Rust)]`
  and `#![targets("x86_64-linux")]`;
- the AnTT symbols that appear in clauses, `≡`, `≤`, `→`, `×`, `⊎`, `λ`,
  `ℕ`, `ℤ` and operator names such as `◌+◌`.

A clause's braces are highlighted as Rattle with those symbols, rather
than by embedding `source.antt`. That keeps this file usable on its own,
in editors that have no AnTT grammar installed; embedding is the natural
next step once both grammars ship together.

## VS Code

Copy this folder into an extension, or point a minimal one at it:

```json
{
  "name": "rattle",
  "publisher": "rattle",
  "version": "0.1.0",
  "engines": { "vscode": "^1.80.0" },
  "contributes": {
    "languages": [{
      "id": "rattle",
      "aliases": ["Rattle"],
      "extensions": [".rt"],
      "configuration": "./language-configuration.json"
    }],
    "grammars": [{
      "language": "rattle",
      "scopeName": "source.rattle",
      "path": "./rattle.tmLanguage.json"
    }]
  }
}
```

With that `package.json` beside the two files here, `code
--extensionDevelopmentPath=.` loads it, and `.rt` files highlight without
being mistaken for Rust — which matters, because the differences
(contracts, linear types, operators that need proofs) are exactly what a
reader should notice.

## Other editors

Any editor that reads TextMate grammars can use the file directly:
Sublime Text (as a `.sublime-syntax` conversion or via a package), TextMate
itself, and `bat --map-syntax '*.rt:Rattle'` once the grammar is in its
syntax folder. Helix and Neovim prefer tree-sitter; AnTT's grammar under
`antt/editors/tree-sitter/` is the model to follow for a `.rt` one, and
its README explains the build. Until then, both can fall back to this
grammar through their TextMate support where available, or simply treat
`.rt` as Rust and lose only the contract highlighting.

## Checking a change

The grammar uses no Oniguruma-only constructs, so each pattern also
compiles as a Python or JavaScript regular expression. A quick check is
to parse the JSON, compile every `match`/`begin`/`end` pattern, and match
the scopes above against a file with contracts, such as
`rattle/examples/chunks/src/lib.rt`. The real test is opening that file
and `rattle/tests/programs/separate/a/src/lib.rt` in an editor: clauses,
attributes and AnTT symbols should stand out from the Rust-like code
around them, and strings, lifetimes and macros should not swallow the
rest of a line.
