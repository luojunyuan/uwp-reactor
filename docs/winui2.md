# WinUI 2.8.7 可选支持方案

**状态：设计提案，尚未实现。** 当前 `uwp-reactor` 只使用系统 `Windows.UI.Xaml`。
下文的 `winui2` feature、`muxc` 模块和应用样式选项均为拟议接口。

## 应用如何选择

默认构建保持现有 Windows 10 UWP 外观。应用需要 WinUI 2 时，在自己的
`Cargo.toml` 中显式启用 `winui2`。以仓库里的示例为例：

```toml
[dependencies]
uwp-reactor = { workspace = true, features = ["winui2"] }
```

所有 `Microsoft.UI.Xaml.Controls` 控件统一放在 `uwp_reactor::muxc` 下。
原生 UWP 控件保留现有路径。两套控件可以出现在同一棵视图树中。

```rust
use uwp_reactor::*;

let system_nav = NavigationView::new();
let winui_nav = muxc::NavigationView::new();

let content = StackPanel::new().children((
    ProgressRing::new(),
    muxc::ProgressRing::new(),
    muxc::NumberBox::new(),
));
```

这与 UWP XAML 中的 `<NavigationView />` 和 `<muxc:NavigationView />` 对应。
即使系统没有同名控件，也使用 `muxc::NumberBox` 这样的限定名称。
crate 根模块只在启用 feature 时公开 `pub mod muxc`，不做 `pub use muxc::*`。
切换样式不会改变 `NavigationView::new()` 创建的原生类型。

## 控件与样式

Cargo feature 决定编译和打包哪些依赖。应用在启动时独立选择全局资源字典。
浅色、深色和跟随系统仍由现有的 `WindowTheme` 控制。

| 构建 | 应用资源选项 | 预期行为 |
| --- | --- | --- |
| 默认 | `System` | 使用系统资源，不探测、还原或部署 WinUI 2 |
| `winui2` | `System` | 保留系统控件样式，验证各个 `muxc` 控件所需的局部资源 |
| `winui2` | `Version1` | 合并经典 Fluent 资源，使用 Windows 10 风格 |
| `winui2` | `Version2` | 合并新版 Fluent 资源，使用 Windows 11 风格 |

以 `System` 为默认值。选择 `Version1` 或 `Version2` 时，显式设置
`XamlControlsResources.ControlsResourcesVersion`，在创建首个控件前将字典加入
`Application.Resources.MergedDictionaries`。保留应用已有的资源及其覆盖顺序。
若某个控件依赖全局字典，需要记录该限制，不能静默切换整个应用的样式。

2.8.7 的[生成属性](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.7/dev/Generated/XamlControlsResources.properties.cpp)
将资源版本初始化为 `Version2`。[资源实现](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.7/dev/dll/XamlControlsResources.cpp)
按线程记录版本。第二视图需要在自己的 UI 线程核对资源版本，避免跨线程传递 XAML 对象。

## 实现边界

沿用一个 `uwp-reactor` crate 和现有的[组件运行时](uwp-reactor-architecture.md)。
两套控件共用 `View`、状态、消息、生命周期和差异计算。

| 拟议位置 | 职责 |
| --- | --- |
| `src/muxc/` | 公开 WinUI 2 控件声明及其专属类型。为同名控件分配不同的对象标识，确保切换类型时重建原生对象。 |
| `src/native/muxc/` | 隔离私有 WinRT 绑定、原生控件创建、资源加载及元数据提供器。 |
| [build.rs](../crates/uwp-reactor/build.rs) 和 `winui2.txt` | 仅在启用 feature 时读取已还原的 WinMD。隔离同名投影，复用 UWP 基础类型，保留上游 `.dead_code()` 和可见性规则。 |
| [app_shim.rs](../crates/uwp-reactor/src/native/app_shim.rs) | 通过 `IXamlMetadataProvider` 将 WinUI 2 类型查询委托给 `Microsoft.UI.Xaml.XamlTypeInfo.XamlControlsXamlMetaDataProvider`。 |
| [app/mod.rs](../crates/uwp-reactor/src/native/app/mod.rs) | 在首次启动时应用资源配置，重复激活时避免重复合并，创建第二视图时传递配置值。 |
| [style.rs](../crates/uwp-reactor/src/native/xaml/style.rs) | 按所选资源检查主题画刷和命名样式，保留系统 UWP 对缺失样式的处理。 |

## 还原与打包

由显式的还原步骤固定 [Microsoft.UI.Xaml 2.8.7](https://www.nuget.org/packages/Microsoft.UI.Xaml/2.8.7)。
`build.rs` 读取 `lib/uap10.0/Microsoft.UI.Xaml.winmd`，不联网安装依赖。
启用 feature 但缺少 WinMD 时，构建错误应给出缺失路径和还原方法。

在[示例打包脚本](../examples/run.ps1)中让构建与打包共用同一选项。仅为启用
WinUI 2 的构建向[应用清单](../examples/Package.appxmanifest)的副本添加以下依赖。
NuGet 版本为 `2.8.7`，对应的 x64 和 ARM64 框架包版本均为 `8.2501.31001.0`。

```xml
<PackageDependency
    Name="Microsoft.UI.Xaml.2.8"
    MinVersion="8.2501.31001.0"
    Publisher="CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US" />
```

本地部署时检查目标架构的框架包。NuGet 内的路径为
`tools/AppX/<arch>/Release/Microsoft.UI.Xaml.2.8.appx`。声明依赖后，即使应用选择
`System` 样式，部署仍需要该框架。默认包和扩展包应分别暂存，防止复用错误的清单或二进制文件。

## 控件范围与验收

对照[当前缺失的 17 个对象](tag101-uwp-port.md#missing-objects)，按以下顺序推进。
包中存在同名控件只说明可以开展适配，属性、事件和容器行为仍需逐项验证。

| 阶段 | 目标 |
| --- | --- |
| 资源与共存 | 用 Gallery 验证三种资源选项，用 `secondary-window` 验证多视图。比较系统与 `muxc` 版 `NavigationView`、`ProgressRing`。 |
| 基础控件 | `NumberBox`、`InfoBar`、`InfoBadge`、`Expander`、`ImageIcon`、`RadioButtons` |
| 容器与交互 | `BreadcrumbBar`、`ItemsRepeater`、`TabView`、`TabViewItem`、`TeachingTip` |
| 独立评估 | `WebView2` 另行验证 SDK、加载器和运行时部署，考虑单独的 `webview2` feature。 |
| 2.8.7 未提供 | `ScrollView`、`SelectorBar`、`SelectorBarItem`、`SystemBackdropElement`、`TitleBar` |

验收时分别构建默认包和扩展包，覆盖 x64 与 ARM64。默认包应能在未安装 WinUI 2
的环境中启动，原有 65 个对象的契约保持不变。扩展包需验证同名控件共存、事件回调、
资源覆盖、浅色和深色主题、重复激活及子窗口关闭后重新打开的行为。
