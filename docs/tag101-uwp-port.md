# tag 101 reactor architecture on UWP

The crate follows the component boundaries used by `windows-rs` tag `101` while keeping the native surface on `Windows.UI.Xaml`.

## Component boundaries

- `component/context.rs` exposes lifecycle and view context entry points.
- `component/scope.rs` owns typed factories, retained component scopes, input application, message dispatch, task groups, and effect slots.
- `component/effects.rs` compares dependency values, retains unchanged effects, runs cleanup for changed effects, and cleans retired scopes.
- `component/tasks.rs` provides `CancellationToken`, `ComponentTask`, and `TaskGroup`. Background work can be cancelled when a scope or the root runtime retires.
- `component/messaging.rs` provides the ordered shared message queue. Each message receives a sequence number, wake-ups are coalesced, and a closed runtime rejects new work.
- `component/provider.rs` contains context provider exports.

## Native UWP boundaries

- `native/app/application.rs` keeps the application entry boundary separate from runtime state.
- `native/message_queue.rs` adapts the shared queue to `CoreDispatcher` delivery.
- `native/mod.rs` owns the UWP runtime, root scope, dispatcher scheduling, and lifecycle teardown.
- `reconcile/runtime.rs` applies a rendered tree to `Window.Content` and drains queued messages.
- `reconcile/relations.rs` preserves keyed child identity and positional unkeyed identity.
- `reconcile/attachments.rs` retires event revokers before native event handlers are attached again.

The port deliberately uses `Windows.UI.Xaml.Application`, `Window.Current`, `CoreDispatcher`, and UWP controls. It does not depend on WinUI 3, Windows App SDK, or a desktop-only host.

## Verification

The library tests cover retained scopes, effect dependency retention and cleanup, task cancellation, and ordered message queue behavior. The workspace is built for `x86_64-uwp-windows-msvc` after the host tests pass.
