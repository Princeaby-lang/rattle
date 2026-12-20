# The types of fields that `crates/antt-elab/src/matter/constructor_arity.rs` declares

*Made by `tols/codes-page/codes.py --write` from the declarations in the sources. `devlop.sh` fails if they differ, so do not edit it by hand.*

How to read them: `README.md`.

## `OutOfOrder`

On which side of its place `{z = p}` or `⦃z = p⦄` stands.

| Form | Variant | What it says | Fields |
|---|---|---|---|
| `instance-to-early` | `InstanceToEarly` | to early, and the field is an instance field, written in `⦃ ⦄` | none |
| `instance-to-late` | `InstanceToLate` | to late, likewise | none |
| `to-early` | `ToEarly` | the field comes later in the constructor's type: after an explicit field for which no pattern is written yet | none |
| `to-late` | `ToLate` | the field comes earlier in the constructor's type than the patterns before the name reach | none |
