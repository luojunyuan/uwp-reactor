# Windows-rs 0.101 baseline

The crate uses the exact crates.io `windows-rs` 0.101.0 packages. Runtime and generator
dependencies are declared in the workspace manifest with `=0.101.0`, so a normal checkout does
not need to initialize the optional `reference/` submodules.

The `reference/` directory is a read-only upstream snapshot for comparison. It is not a Cargo
dependency and it is not read during the build. The small set of `Windows.UI.Xaml` RDL files and
the reactor schema needed for projection generation are vendored under `crates/uwp-reactor/metadata`.

The compatibility baseline includes these packages:

- `windows`
- `windows-bindgen`
- `windows-collections`
- `windows-core`
- `windows-future`
- `windows-numerics`
- `windows-rdl`
- `windows-reference`
- `windows-threading`
- `windows-time`

To verify the dependency source and version, use:

```powershell
cargo tree -p uwp-reactor
cargo metadata --format-version 1 --no-deps
```
