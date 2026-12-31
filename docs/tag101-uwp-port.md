# windows-reactor 0.101.0 on UWP

The [vendored schema](../crates/uwp-reactor/metadata/schema.toml)
declares 82 object kinds, including structural and data nodes. The default UWP schema
includes 65. The [schema test](../crates/uwp-reactor/src/tests/declarations.rs)
checks every name. A match indicates a declaration and does not certify every property,
event, Windows build or device.

## Missing objects

| Reference object | System UWP support and alternatives |
| --- | --- |
| `BreadcrumbBar` | Compose navigation buttons in a panel. |
| `Expander` | Use a toggle with conditional content. |
| `ImageIcon` | Use `BitmapIcon` for a URI or `Image` for image content. |
| `InfoBadge` | Compose a badge with `Border` and `TextBlock`. |
| `InfoBar` | Compose an inline message with an optional dismiss button. |
| `ItemsRepeater` | Use `ListView::virtual_source` to realize rows in native UWP containers. |
| `NumberBox` | Parse and validate `TextBox` input in the component. |
| `RadioButtons` | Group individual `RadioButton` controls. |
| `ScrollView` | Use `ScrollViewer`. The reference scroll metrics and request API are unavailable. |
| `SelectorBar` | Use a selection control or `Pivot`. |
| `SelectorBarItem` | Use the corresponding item for the chosen control. |
| `SystemBackdropElement` | Use system brushes. Desktop backdrop materials are unavailable. |
| `TabView` | `Pivot` supports page selection. Add, close and reorder require custom handling. |
| `TabViewItem` | `PivotItem` supports a header and page content. |
| `TeachingTip` | `ToolTip` and flyouts cover simpler cases. |
| `TitleBar` | `window_frame` sets the title and renders its content under the system title bar. |
| `WebView2` | No WebView2 runtime integration or typed WebView2 reference. |

Microsoft.UI.Xaml 2.8 is outside this port. There is no build-time probe, manifest
dependency, automatic resource installation or feature for that package. The
[WinUI 2.8.7 proposal](winui2.md) maps these omissions to potential `muxc` controls
and describes how applications could opt into their styles.

## Partial support

| Area | Current behavior |
| --- | --- |
| Window hosting | `ComponentContext::open_window` creates an independent UWP view with its own UI thread and `Send` input. The application model publishes a primary view. No raw HWND, tray, desktop placement, presenter settings, per-window icons or Mica. |
| NavigationView | The system version has pane content and flat menu items. Footer menu collections, nested navigation items and item expansion are absent. |
| ProgressRing | Supports `is_active`. UWP lacks determinate progress and range values on this control. Use `ProgressBar` for numeric progress. |
| Border | The WinUI protected pointer cursor property is unavailable. |
| Icons | Symbol, glyph, URI bitmap and path icons are supported. Encoded and SVG images use `Image`. |
| Virtualization | `VirtualSource` uses `ListViewBase.ContainerContentChanging` and pooled UWP containers. Explicit items and a virtual source are mutually exclusive. |
| Windows versions | Recent SDK interfaces are queried when needed. The manifest alone does not guarantee those interfaces exist on every Windows 10 build. |

## Verification

```powershell
cargo test --workspace --target x86_64-pc-windows-msvc
cargo build --workspace
cargo build --workspace --target aarch64-uwp-windows-msvc
```

Host tests cover contracts, queues, selection, callbacks, application state, image caching
and collection behavior. Use the [packaged examples](../README.md#examples) to exercise UWP activation,
input and rendering. Cross-compilation alone does not verify ARM64 runtime behavior.
