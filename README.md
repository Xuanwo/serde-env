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

serde-env touches the four tag shapes differently; the sections below only
claim what is verified:

### Externally tagged enums

The default derive is externally tagged: `deserialize_enum` picks the variant
from the node's value, so `CHOICE=Echo` with a struct variant `Echo { level }`
selects `Echo` and its typed payload fields read `CHOICE_LEVEL`. This works
with both the released and the nested entry points. A structural node without
a value errors with `no variant found`.

### Untagged enums

Untagged (`#[serde(untagged)]`) enums deserialize through `deserialize_any`.
With the released entry points, a structural node (empty value with child
keys) presents as its empty string value, so a leading `Text(String)`
variant is selected. The nested entry points present structural nodes as
maps instead, which can select a different variant (e.g. `Object`); choose
the entry point deliberately per call site.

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
  `serde_with::StringWithSeparator<serde_with::formats::CommaSeparator, u16>`;
- enums that need full control can implement `Deserialize` manually and
  drive `deserialize_map` to read keys and typed values directly.

Scope of the direct-children guarantee:

- The nested mode presents structural nodes as maps of their **direct
  children** only where serde buffers through `deserialize_any`: the tag,
  the variant fields and nested payloads of an internally tagged enum.
  Nothing is duplicated at ancestor levels and `deny_unknown_fields` sees
  no synthetic keys.
- Fields typed as explicit maps (`HashMap`/`BTreeMap`) keep the released
  flattened path keys in both modes: with `APP_GROUP_NAME=leaf`, an explicit
  map sees `app`, `app_group` and `app_group_name` (the leaf repeats at its
  ancestors). A map of internally tagged enums fails there: the extra
  flattened leaf entries reach the enum as plain strings. Wrapping the enum
  value in an ordinary struct does not help.
- A map nested inside an **already-buffered** internally tagged payload
  works: only the payload's direct children reach it. Verified example:
  `Workflow::Batch { jobs: BTreeMap<String, Job> }` with `MODE=Batch`,
  `JOBS_BUILD_KIND=Run_Shell` and `JOBS_BUILD_COMMAND=echo` deserializes
  `jobs` to `{ "build": Job::Shell { command: "echo" } }`.

Key and value matching:

- env keys are lower-cased and split at underscores into tree segments. The
  tag attribute, payload field names, `#[serde(rename)]` and
  `#[serde(alias)]` names are matched as **keys** and must be single-segment
  and match the lower-cased env key exactly: `#[serde(tag = "kind")]`
  matches `KIND`, but `#[serde(tag = "job_kind")]` never matches `JOB_KIND`
  (error: missing field `job_kind`), and camelCase renames such as
  `leafName` never match (this is also the released behavior for plain
  structs).
- variant names, `#[serde(rename)]` and `#[serde(alias)]` of variants are
  matched against the **value** of the tag env var, exactly: values are not
  split at underscores, so `KIND=Run_Shell` selects
  `#[serde(rename = "Run_Shell")]` (and `KIND=Execute_Shell` its alias), and
  matching is case-sensitive (`run_shell` errors with `unknown variant`).

Limitations (root cause: [serde-rs/serde#2187](https://github.com/serde-rs/serde/issues/2187),
serde buffers values into an untyped `Content` before the variant is known):

- without an adapter, a payload field only ever sees the env value as a
  string, so plain `bool`, numeric and sequence fields fail with
  `invalid type: string`.

### Adjacently tagged enums (`#[serde(tag = "...", content = "...")]`)

Adjacently tagged enums read a tag and a separate content env key, e.g.
`#[serde(tag = "action_kind", content = "job_content")]` with `ACTION_KIND`
and `JOB_CONTENT_VALUE`. In the verified example above, `from_iter`
(released) fails and `from_iter_nested` deserializes
`Adjacent::Run { value: 42 }`.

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
