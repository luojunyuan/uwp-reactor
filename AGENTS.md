# Repository Rules

## Reference sources

- `reference/` contains read-only upstream snapshots used for comparison and historical research.
- Do not edit files under `reference/` and do not add runtime or build dependencies pointing into it.
- A fresh checkout must build without initializing either reference submodule.
- When an upstream API is needed, use the pinned crates.io `windows-rs` 0.101.0 packages or copy the
  minimal, reviewed metadata needed by this project into the owning crate.
- Keep changes to the port and its local metadata separate from upstream reference snapshots.

## Windows dependencies

- Keep all direct `windows-*` workspace dependencies on the exact `0.101.0` release unless the task
  explicitly changes the compatibility baseline. Compatible transitive support crates may have a
  newer patch release when required by crates.io.
- The default runtime targets system `Windows.UI.Xaml`. Microsoft.UI.Xaml remains an opt-in layer.

## Verification

- Run `cargo fmt --all -- --check` and `cargo test --workspace` after dependency or projection changes.
- Do not remove the generator's dead-code checks or make generated bindings public merely to silence
  warnings.
