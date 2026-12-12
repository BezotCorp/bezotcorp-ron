# bezotcorp-ron

[English](../../README.md) · **Français**

Lecture de données RON depuis des fichiers ou des chaînes et écriture de types Rust compatibles avec Serde.

## Installation

```toml
[dependencies]
bezotcorp-ron = "0.1.0"
```

## Exemple

```rust
use bezotcorp_ron::io::read_ron_str;

let value: u32 = read_ron_str("42").unwrap();

assert_eq!(value, 42);
```

## Fonctionnalités

- Désérialiser des documents RON depuis des fichiers.
- Désérialiser des valeurs RON depuis des chaînes.
- Sérialiser des valeurs Rust dans des fichiers RON.
- Distinguer les erreurs d’entrée-sortie et de sérialisation.

## Modules

| Module          | Utilisation                        |
| --------------- | ---------------------------------- |
| `io`            | Lecture et écriture de données RON |
| `ron_io_error`  | Définition des erreurs             |
| `ron_io_result` | Type de résultat                   |

## Licence

[Apache-2.0](../../LICENSE)
