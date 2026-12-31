# UWP Reactor runtime

The default `uwp-reactor` API ports the component and reconciliation code from
the Windows Reactor 0.101.0 API baseline.
The [port matrix](tag101-uwp-port.md) tracks unsupported controls and platform limits.
The [WinUI 2.8.7 proposal](winui2.md) describes the planned opt-in `muxc` namespace
and application resource choices.

## Building the XAML projection

[build.rs](../crates/uwp-reactor/build.rs) compiles the pinned local Windows.UI.Xaml RDL files,
then passes the resulting metadata and both text filters to windows-bindgen.
[projection.txt](../crates/uwp-reactor/projection.txt) selects UWP activation, views and dispatcher types.
[reactor.txt](../crates/uwp-reactor/reactor.txt) adds the interfaces, dependency properties,
automation, dispatch and interop needed by the port. Cargo tracks changes to both lists.
The private projection is generated in `OUT_DIR` with the crates.io `windows-bindgen = 0.101.0`
visibility and unused-code checks. The RDL inputs live under `crates/uwp-reactor/metadata`.
No Microsoft.UI.Xaml package or Windows App Runtime is required.

The checked-in generated Rust files are a UWP subset of the upstream schema. The native
file also uses UWP-specific interface casts. Regenerating the upstream WinUI files directly
would overwrite those changes. The schema test checks exact object names against the pinned
schema after removing the 17 entries in the port matrix. It does not measure property parity.

## Execution

1. `App::run_component` and `App::run_application` initialize COM, then pass a one-shot
   startup factory into `Application::Start`. The initial input must be Send. The UWP UI
   thread creates the component in `IApplicationOverrides::OnLaunched`. A subsequent launch
   activates the current window.
2. The component layer expands nested inputs and context providers, retains scopes by key,
   routes messages, and owns effects, cleanup and cancellable work.
3. The reconciliation layer plans property changes, relation edits, subscriptions and object
   retirement. Native feedback records changes before invoking the relevant callbacks.
4. The XAML adapter installs the root in `Window.Current.Content`. `CoreDispatcher.RunAsync`
   wakes UI work and `DispatcherTimer` supplies one-shot timers. Native controls, event
   revokers, component state and callback registries stay on the UI thread.
5. `ApplicationView` supplies the title, minimum size and best-effort resize requests.
   The system owns window placement and the title bar.

## Independent views

`ComponentContext::open_window` asks `CoreApplication` for a second view. Only its input and
policy cross apartments. The destination dispatcher creates a new host, mounts its root,
and asks `ApplicationViewSwitcher` to show it. Returning `true` means that dispatch succeeded.
Consolidation or a failed show request releases the secondary host. The primary window exits
through `Application.Exit`. A secondary view closes through its own `Window.Close`.

## Virtual lists

A `ListView` accepts explicit items or a `VirtualSource`. The keyed source exposes a count,
a key lookup, a row builder and a revision for changes in key order. The adapter publishes
item tokens to UWP. `ContainerContentChanging` realizes the requested row in a reusable
container. Recycling retires its component scope and releases its subscriptions.
The [virtual list](../examples/virtual/src/main.rs) demonstrates an editable source.

