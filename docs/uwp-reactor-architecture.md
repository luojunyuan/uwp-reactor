# UWP Reactor runtime

`uwp-reactor` follows the component and reconciliation model from `windows-rs` tag `101`. The
source reference is `reference/windows-rs/crates/libs/reactor` at
`windows-rs/tree/101`.

## Runtime layers

The runtime has three layers with separate responsibilities.

1. Component declarations own input, state, messages, and the `view` function.
2. The declaration layer stores views as a retained tree. `Key` and `KeyedView` provide stable
   identity for component and native nodes.
3. The UWP adapter creates and updates `Windows.UI.Xaml` objects and registers UWP event
   revokers. It does not depend on WinUI 3 or Windows App Runtime.

`Component::input_changed` keeps an existing component instance when its input changes. Nested
components are declared with `View::component` or `component(key, input)`. The runtime retains
nested instances by their component path and routes messages back to that path before running a
new reconciliation pass.

`ComponentSender` exposes the typed message channel from either lifecycle context. `Context<T>` and
`provide` carry typed values through a view subtree, which keeps shared state separate from native
controls. `forward`, `message`, and `callback` keep event-to-message wiring typed. Background work
queues a message and uses the UWP `CoreDispatcher` before touching the retained XAML tree.

## UWP boundary

The UWP lifecycle remains `Windows.UI.Xaml.Application::Start` with
`IApplicationOverrides::OnLaunched`. Native controls are projected from the Windows SDK metadata
under `reference/windows-rs/metadata/winrt`. This is the platform-specific part of the port. The
component model, keyed identity, input updates, and message routing stay independent of the
projection.

The current UWP control surface contains `TextBlock`, `TextBox`, `Button`, `CheckBox`,
`ToggleSwitch`, `Slider`, `ProgressBar`, and `StackPanel`. New controls should be added by extending
the UWP projection filter and the native reconciliation table while keeping the declaration and
component layers unchanged.

The migrated examples are `counter`, `component-input`, `controlled`, `async-state`, and `context`.
`demo-gallery` combines the same patterns in one packaged application.

## Verification

Use the UWP target for builds and package launches.

```powershell
cargo check --workspace
cargo build -p demo-gallery --target x86_64-uwp-windows-msvc
winapp run .\target\x86_64-uwp-windows-msvc\debug `
  --manifest .\examples\demo-gallery\Package.appxmanifest `
  --executable demo-gallery.exe
```

