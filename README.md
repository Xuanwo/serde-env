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

Enums without `#[serde(tag = "...")]` — externally tagged (the default) and
untagged — keep the released behavior: a node with an empty value and child
keys (a structural node) deserializes as its empty string value, so an
untagged enum keeps matching its leading `Text(String)` variant.

### Internally tagged enums (`#[serde(tag = "...")]`)

serde's derive for internally tagged enums buffers the whole value into an
untyped `Content` before the variant is known
([serde-rs/serde#2187](https://github.com/serde-rs/serde/issues/2187)), so
structural nodes must deserialize as maps. Use the opt-in nested entry
points (`from_env_nested`, `from_iter_nested`, and the `_with_prefix`
variants) for that:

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

Scope of the direct-children guarantee:

- The nested mode presents structural nodes as maps of their **direct
  children** only where serde buffers through `deserialize_any`: the tag,
  the variant fields and nested payloads of an internally tagged enum.
- Fields typed as explicit maps (`HashMap`/`BTreeMap`) keep the released
  flattened path keys: with `APP_GROUP_NAME=leaf`, an explicit map sees
  `app`, `app_group` and `app_group_name` (the leaf repeats at its
  ancestors). Internally tagged enums cannot be used as the value type of
  such an explicit map; wrap them in a struct or implement `Deserialize`
  manually.

Limitations:

- without an adapter, a payload field only ever sees the env value as a
  string, so plain `bool`, numeric and sequence fields fail with
  `invalid type: string`;
- the tag, variant payload fields, `#[serde(rename)]` and `#[serde(alias)]`
  names must be **single-segment env keys** at the enum's node. An
  underscore splits the env key into tree segments, so
  `#[serde(tag = "job_kind")]` does not match the env var `JOB_KIND` (error:
  missing field `job_kind`); use a single-segment name like `kind` instead.
  The same applies to payload fields (`command_name` needs a typed nested
  payload) and to renames/aliases (`#[serde(alias = "text")]` matches the
  sibling env key `TEXT`);
- env keys are lower-cased, and fields/renames/aliases must match exactly;
  camelCase names never match (this is also the released behavior for plain
  structs);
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
