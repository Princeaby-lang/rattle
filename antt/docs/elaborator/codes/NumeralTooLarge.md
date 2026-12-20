# The findings of the kind `NumeralToLarge`

*Made by `tols/codes-page/codes.py --write` from the declarations in the sources. `devlop.sh` fails if they differ, so do not edit it by hand.*

Declared in `crates/antt-elab/src/matter/numeral_to_large.rs`. What the columns are: `README.md`.

| Code | Variant | What was found | Fields |
|---|---|---|---|
| `numeral-to-large` | `WrittenOutInConstructors` | A numeral is checked against a data type shaped like the natural numbers, and is more than `most`. `at`: the type that it is checked against. | `digits: Quoted`; `at: ShownTerm`; `most: u64` |
