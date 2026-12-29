# uwp-reactor

The project uses a pinned nightly Rust toolchain with `rust-src`.

Build the demo

```powershell
cargo build -p demo-gallery
```

Run the demo on Windows

```powershell
winapp run .\target\x86_64-uwp-windows-msvc\debug --manifest .\examples\demo-gallery\Package.appxmanifest --executable demo-gallery.exe
```

> `winget install winapp` if you don't have it.

The runtime model and the UWP-specific port boundary are documented in
[`docs/uwp-reactor-architecture.md`](docs/uwp-reactor-architecture.md).

The migrated tag 101 samples are available as `uwp-counter`, `uwp-component-input`,
`uwp-controlled`, `uwp-async-state`, and `uwp-context`. Build them for UWP with

```powershell
cargo check --workspace
cargo build -p uwp-counter --target x86_64-uwp-windows-msvc
cargo build -p uwp-component-input --target x86_64-uwp-windows-msvc
cargo build -p uwp-controlled --target x86_64-uwp-windows-msvc
cargo build -p uwp-async-state --target x86_64-uwp-windows-msvc
cargo build -p uwp-context --target x86_64-uwp-windows-msvc
```

For ARM64

```powershell
cargo build -p demo-gallery --target aarch64-uwp-windows-msvc
```
