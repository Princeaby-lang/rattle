# json

JSON for the Rattle back end: a `Value`, `decode` and `encode`, with no I/O. Tracking: [#69](https://github.com/openrattleorg/rattle/issues/69).

```rust
let value = json::decode(r#"{"name": "rattle", "stars": 5}"#)?;
assert_eq!(value.get("name").and_then(|v| v.as_str()), Some("rattle"));
let text = json::encode(&value); // {"name":"rattle","stars":5}
```

| Rule | Why |
|---|---|
| Accepts exactly RFC 8259: no trailing commas, leading zeros, lone surrogates or text after the value | What we accept, every other JSON reader accepts too |
| Nesting deeper than 128 is refused | A hostile body cannot overflow the stack |
| A key written twice is refused | Readers that keep the first and readers that keep the last can't be made to disagree |
| Object keys keep their written order | `encode(decode(t))` changes only whitespace |
| A number that is not finite is written as `null` | JSON has no `Infinity` or `NaN`; this matches `JSON.stringify` |

```sh
stack/test.sh json
```
