# uwp-reactor

A Rust port of [Windows Reactor 0.101.0](https://github.com/microsoft/windows-rs/tree/101/crates/libs/reactor)
for packaged UWP apps. The runtime uses the system `Windows.UI.Xaml` controls on Windows 10
and later by default. The optional [`winui2` feature](docs/winui2.md) adds Microsoft.UI.Xaml
2.8.7 controls in `uwp_reactor::muxc`. Both configurations run without the Windows App SDK.

![The UWP controls gallery with Windows 10 light theme](docs/gallery-home.png)

[Dark theme](docs/gallery-dark.png) · [Examples](#examples) ·
[Control support and omissions](docs/tag101-uwp-port.md) ·
[Runtime architecture](docs/uwp-reactor-architecture.md)

## Use as a Git dependency

```toml
[dependencies]
uwp-reactor = { git = "https://github.com/luojunyuan/uwp-reactor.git" }
```

Cargo skips both upstream reference submodules. To browse those snapshots manually,
use `git submodule update --init --checkout` in a local clone. For the optional
`winui2` feature, [configure the WinUI 2 metadata directory](docs/winui2.md#在应用中启用)
in your application. The [toolkit](https://github.com/luojunyuan/uwp-reactor-toolkit)
provides settings cards, expanders and a custom title bar.

## Run the gallery

Use Windows with Visual Studio C++ build tools, the Windows SDK, UWP C++ libraries,
Rust via rustup and the Windows App Development CLI (`winget install winapp`).
Enable Developer Mode for local package registration. The samples target Windows 10
version 2004 (build 19041) or later and declare the Microsoft VCLibs 14 framework.

```powershell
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

Use `-Arch arm64` to select ARM64, `-Release` for optimized builds, or `-StageOnly` to prepare
the package layout without registering or launching it. `-NoBuild` reuses the binary
previously staged for the same sample, architecture, profile, feature and resource version.

## Optional WinUI 2 controls

Restore the pinned NuGet package once, then launch the gallery and open **WinUI 2**.
The default build skips this restore and has no Microsoft.UI.Xaml dependency.

```powershell
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File .\scripts\restore-winui2.ps1
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File .\examples\run.ps1 -Sample gallery -WinUI2 -Resources Version2 -Detach
```

The launcher checks for the matching Microsoft.UI.Xaml.2.8 framework and shows the local
installation command if needed. `-WinUI2` alone keeps system styles. Choose `Version1`
for classic Fluent styles or `Version2` for updated Fluent styles. The gallery's Settings
page switches between light, dark and system themes independently of this choice.
The [WinUI 2 guide](docs/winui2.md) covers Cargo setup, offline restore, application
resources, control APIs, package dependencies and secondary views.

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
