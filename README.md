# Laravel Feature Snapshots

Capture resolved Laravel Rust 0.2 feature flags and compare two snapshots to see additions, removals, and changed values. Snapshot entries and nested JSON objects are sorted by key for reviewable, repeatable JSON.

## Install

```toml
[dependencies]
laravel-feature-snapshots = { git = "https://github.com/byteminus/laravel-feature-snapshots", tag = "v1.0.0" }
```

## Capture typed Laravel flags

Inside a Laravel application context, resolve your application's existing flags and record their values under their registered names.

```rust
use laravel::feature::{self, flag};
use laravel_feature_snapshots::Snapshot;

#[flag]
fn new_checkout() -> bool {
    false
}

async fn capture() -> Result<Snapshot, Box<dyn std::error::Error>> {
    let mut snapshot = Snapshot::new();
    snapshot.record_flag(new_checkout, feature::value(new_checkout).await.map_err(|error| error.to_string())?)?;
    Ok(snapshot)
}
```

For a scoped flag, pass the result of `scope.features().value(flag).await?` into `record_flag`. Capture the same deliberately chosen scope when comparing environments. Capture only flags and rich values intended for the snapshot audience.

## Compare snapshots

```rust
use laravel_feature_snapshots::{FlagState, Snapshot};

let mut before = Snapshot::new();
before.insert("new_checkout", FlagState::Inactive).unwrap();

let mut after = Snapshot::new();
after.insert("new_checkout", FlagState::Enabled).unwrap();
after.insert("new_search", FlagState::Enabled).unwrap();

for change in before.diff(&after) {
    println!("{}: {:?} → {:?}", change.name, change.before, change.after);
}
```

A missing side marks an addition or removal. Disabled boolean flags and absent rich values are recorded explicitly as inactive. Save and load snapshots with `serde_json::to_writer_pretty` and `serde_json::from_reader`. Duplicate names are rejected on insertion and deserialization.

Run the [Laravel application example](examples/laravel.rs) locally with `cargo run --example laravel`. The example uses an in-memory feature store.

## Develop

```sh
cargo fmt --check
cargo test --locked --all-targets
```

MIT licensed. This is an independent ByteMinus package for Laravel Rust.
