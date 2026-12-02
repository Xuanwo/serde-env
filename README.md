# serde-env &emsp; [![Build Status]][actions] [![Latest Version]][crates.io]

[Build Status]: https://img.shields.io/github/actions/workflow/status/Xuanwo/serde-env/ci.yml?branch=main
[actions]: https://github.com/Xuanwo/serde-env/actions?query=branch%3Amain
[Latest Version]: https://img.shields.io/crates/v/serde-env.svg
[crates.io]: https://crates.io/crates/serde-env

Deserialize env into structs via serde

## Quick Start

```rust
use serde::Deserialize;
use serde_env::from_env;

#[derive(Debug, Deserialize)]
struct Cargo {
    home: String,
}

#[derive(Debug, Deserialize)]
struct Test {
    home: String,
    cargo: Cargo,
}

fn main() {
    let t: Test = from_env().expect("deserialize from env");

    assert!(!t.home.is_empty());
    assert!(!t.cargo.home.is_empty());
    println!("{:?}", t)
}
```

## Enums

### Externally tagged enums

Externally tagged (`#[serde(untagged)]` and default) enums keep the released
behavior: a node with an empty value and child keys deserializes as its empty
string value, so untagged enums keep matching their leading `Text(String)`
variant.

### Internally tagged enums (`#[serde(tag = "...")]`)

Internally tagged enums buffer their whole value before the variant is known,
so a structural node (the env root or a nested group) must deserialize as a
map. Use the opt-in nested entry points for that:

```rust
use serde::Deserialize;
use serde_env::from_env_nested;

#[derive(Debug, PartialEq, Deserialize)]
#[serde(tag = "kind")]
enum Command {
    // Env: KIND=Echo, TEXT=hello
    Echo { text: String },
    // Env: KIND=Unit
    Unit,
}

fn main() {
    // With KIND=Echo and TEXT=hello set:
    let cmd: Command = from_env_nested().expect("deserialize from env");
    assert_eq!(cmd, Command::Echo { text: "hello".into() });
}
```

Supported:

- unit variants and variants whose payload fields are strings;
- nested payload structs through `PREFIX_FIELD` style env keys, e.g. a field
  `group: Group` with `GROUP_NAME` maps to `group.name`;
- payloads that need `bool`/numbers/sequences work through field-level
  serde adapters, e.g. `serde_with::DisplayFromStr` or
  `serde_with::StringWithSeparator<serde_with::formats::CommaSeparator, u16>`.

Limitations (root cause: [serde-rs/serde#2187](https://github.com/serde-rs/serde/issues/2187),
serde buffers values into an untyped `Content` before the variant is known):

- a payload field without an adapter only ever sees the env value as a
  string, so plain `bool`, numeric and sequence fields fail with
  `invalid type: string`;
- payload fields are single-segment env keys (`KIND` + `FIELD`); a
  multi-segment path like `FIELD_A_B` needs a typed nested payload instead of
  a flattened `field_a_b` field;
- env keys are lower-cased, and fields/renames must match exactly;
  camelCase renames never match (this is also the released behavior for
  plain structs);
- users who need full control can implement `Deserialize` for the enum
  manually: `deserialize_map` yields the concrete field types.

## Contributing

Check out the [CONTRIBUTING.md](./CONTRIBUTING.md) guide for more details on getting started with contributing to this project.

## Getting help

Submit [issues](https://github.com/Xuanwo/serde-env/issues/new/choose) for bug report or asking questions in [discussion](https://github.com/Xuanwo/serde-env/discussions/new?category=q-a).

## Acknowledgment

This project is highly inspired by [envy](https://github.com/softprops/envy)

#### License

<sup>
Licensed under <a href="./LICENSE">Apache License, Version 2.0</a>.
</sup>
