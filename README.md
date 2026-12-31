# uwp-reactor

A Rust port of [Windows Reactor 0.101.0](https://github.com/microsoft/windows-rs/tree/101/crates/libs/reactor)
for packaged UWP apps. The runtime uses the system `Windows.UI.Xaml` controls on Windows 10
and later. It does not require Microsoft.UI.Xaml 2.8 or the Windows App SDK.

![The UWP controls gallery with Windows 10 light theme](docs/gallery-home.png)

[Dark theme](docs/gallery-dark.png) · [Examples](#examples) ·
[Control support and omissions](docs/tag101-uwp-port.md) ·
[Runtime architecture](docs/uwp-reactor-architecture.md)

## Run the gallery

Use Windows with Visual Studio C++ build tools, the Windows SDK, UWP C++ libraries,
Rust via rustup and the Windows App Development CLI (`winget install winapp`).
Enable Developer Mode for local package registration. The samples target Windows 10
version 2004 (build 19041) or later and declare the Microsoft VCLibs 14 framework.

```powershell
git submodule update --init reference/windows-rs
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File .\examples\run.ps1 -Sample gallery -Detach
```

The launcher builds the selected package, stages its manifest and assets, and launches
it with `winapp`. Use an [example directory name](#examples) for `-Sample`.
Omit `-Detach` to keep the launcher attached. The PowerShell execution policy above
applies only to this invocation.

## Examples

| Sample | Focus |
| --- | --- |
| [gallery](examples/gallery/src/main.rs) | Browse the system XAML controls, search by name and try the Windows 10 light and dark themes. |
| [counter](examples/counter/src/main.rs) | Create a component, handle a message and update a view. |
| [async-state](examples/async-state/src/main.rs) | Run work off the UI thread and send its result back to the component. |
| [virtual](examples/virtual/src/main.rs) | Edit, reorder and recycle keyed rows in a virtualized ListView. |
| [secondary-window](examples/secondary-window/src/main.rs) | Open independent counter windows with their own UWP dispatchers. |

Use `-Arch arm64` to select ARM64, `-Release` for optimized builds, `-NoBuild` to reuse
a binary, or `-StageOnly` to prepare the package layout without registering or launching it.

## Build and test

The [pinned nightly](rust-toolchain.toml) includes `rust-src`. Cargo builds the standard
library for the selected target. The default target is x64 UWP.

```powershell
cargo build --workspace
cargo build --workspace --target aarch64-uwp-windows-msvc
cargo test --workspace --target x86_64-pc-windows-msvc
```

Use the desktop host target for unit tests and Rust documentation tests.
Use the UWP launcher for packaged activation, rendering and input.
