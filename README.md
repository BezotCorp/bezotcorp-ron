# bezotcorp-ron

**English** · [Français](i18n/fr/README.md)

RON file and string deserialization with file serialization for Serde-compatible Rust types.

## Installation

```toml
[dependencies]
bezotcorp-ron = "0.1.0"
```

## Example

```rust
use bezotcorp_ron::io::read_ron_str;

let value: u32 = read_ron_str("42").unwrap();

assert_eq!(value, 42);
```

## Features

- Deserialize RON documents from files.
- Deserialize RON values from strings.
- Serialize Rust values to RON files.
- Report I/O and serialization errors through dedicated error types.

## Modules

| Module          | Purpose                      |
| --------------- | ---------------------------- |
| `io`            | Reading and writing RON data |
| `ron_io_error`  | Error definitions            |
| `ron_io_result` | Result type                  |

## License

[Apache-2.0](LICENSE)
