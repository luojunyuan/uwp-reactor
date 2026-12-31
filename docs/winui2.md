# WinUI 2.8.7 可选支持

`uwp-reactor` 默认使用系统 `Windows.UI.Xaml`。显式启用 `winui2` 后，
可以通过 `uwp_reactor::muxc` 在同一棵视图树中使用 Microsoft.UI.Xaml 2.8.7
控件。两套控件共享组件、状态、消息、生命周期和差异计算。

## 运行示例

使用 [README](../README.md#run-the-gallery) 中的 Windows 开发环境。在仓库根目录运行以下命令。

```powershell
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File .\scripts\restore-winui2.ps1
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File .\examples\run.ps1 -Sample gallery -WinUI2 -Resources Version2 -Detach
```

还原脚本校验 [Microsoft.UI.Xaml 2.8.7](https://www.nuget.org/packages/Microsoft.UI.Xaml/2.8.7)
的 SHA-256，提取 WinMD、许可文件和 x64、ARM64 框架包到
`.packages/Microsoft.UI.Xaml.2.8.7`。已有原始 NuGet 包时可以离线还原。

```powershell
.\scripts\restore-winui2.ps1 -PackagePath C:\packages\microsoft.ui.xaml.2.8.7.nupkg
```

也可以把 `UWP_REACTOR_WINUI2_DIR` 设为已解压的 2.8.7 包根目录的绝对路径。
还原脚本、构建脚本和示例启动器共用此变量。
[build.rs](../crates/uwp-reactor/build.rs) 只在启用 feature 时读取
`lib/uap10.0/Microsoft.UI.Xaml.winmd`，不会联网或安装框架。

Gallery 的 **WinUI 2** 分类提供三个页面。

- **System and WinUI controls** 对照展示系统和 WinUI 的进度环与导航视图。在任一导航栏选择文件夹，另一栏会同步选择。
- **Input and feedback** 用数字输入更新徽章，清空后显示圆点。还可以切换通知级别、展开选项和显示提示。
- **Tabs and collections** 演示面包屑导航、标签页增删和排序，以及 1,000 行按需创建的列表。

在 Settings 中切换浅色、深色或跟随系统。使用下列命令比较资源版本或测试子窗口。

```powershell
.\examples\run.ps1 -Sample gallery -WinUI2 -Resources System -Detach
.\examples\run.ps1 -Sample gallery -WinUI2 -Resources Version1 -Detach
.\examples\run.ps1 -Sample secondary-window -Arch arm64 -WinUI2 -Resources Version2 -Detach
```

## 在应用中启用

通过 Git 依赖时，在应用的 `Cargo.toml` 中声明仓库和 feature。

```toml
[dependencies]
uwp-reactor = { git = "https://github.com/luojunyuan/uwp-reactor.git", features = ["winui2"] }
```

在应用的 `.cargo/config.toml` 中指定项目本地的元数据目录。Cargo 会把相对路径转换为绝对路径。

```toml
[env]
UWP_REACTOR_WINUI2_DIR = { value = ".packages/Microsoft.UI.Xaml.2.8.7", relative = true }
```

在应用根目录用 `cargo metadata` 找到锁文件对应的还原脚本，首次构建前执行一次。

```powershell
$metadata = cargo metadata --format-version 1 | ConvertFrom-Json
$reactor = $metadata.packages | Where-Object name -eq 'uwp-reactor'
$root = Split-Path -Parent (Split-Path -Parent (Split-Path -Parent $reactor.manifest_path))
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File "$root\scripts\restore-winui2.ps1" -Destination ".packages\Microsoft.UI.Xaml.2.8.7"
```

工作区内的应用可以在自己的 `Cargo.toml` 中启用 feature。

```toml
[dependencies]
uwp-reactor = { workspace = true, features = ["winui2"] }
```

系统控件保留原名。WinUI 控件统一使用 `muxc::` 前缀。即使名称相同，
两者也有独立的对象标识。在同一父节点下切换控件类型时，运行时会重建相应的原生对象。

```rust
use uwp_reactor::*;

let system_nav = NavigationView::new();
let winui_nav = muxc::NavigationView::new();

let content = StackPanel::new().children((
    ProgressRing::new().is_active(true),
    muxc::ProgressRing::new().is_indeterminate(false).value(65.0),
    muxc::NumberBox::new().header("Quantity").value(3.0),
));
```

## 选择资源

Cargo feature 控制编译和打包依赖。应用在首次启动时选择资源版本。
`WindowTheme` 独立控制窗口明暗主题。原有的 `App::run_component` 和
`App::run_application` 入口始终默认使用 `System`。

```rust
use uwp_reactor::{App, muxc::ControlsResourcesVersion};

fn main() {
    App::with_resources(ControlsResourcesVersion::Version2)
        .run_component::<MyComponent>(())
        .unwrap();
}
```

配置后的入口还支持 `run_component_with_policy` 和 `run_application`。

| 构建 | 资源版本 | 行为 |
| --- | --- | --- |
| 默认 | 系统资源 | 保留原有 65 个对象，无 WinUI 2 探测、还原或包依赖 |
| `winui2` | `System` | 保留系统控件的默认样式，首次创建 `muxc` 控件时准备模板依赖和局部资源 |
| `winui2` | `Version1` | 全局合并经典 Fluent 资源，使用 Windows 10 风格 |
| `winui2` | `Version2` | 全局合并新版 Fluent 资源，使用 Windows 11 风格 |

`System` 模式下，每个 `muxc` 控件有自己的局部 Version2 字典，作用范围包含其子树。
WinUI 2.8.7 解析通用模板时，部分命名资源必须在应用层可见，例如
`TabViewScrollButtonBackground` 和 `DefaultRepeatButtonStyle`。
[资源适配层](../crates/uwp-reactor/src/native/muxc/resources.rs) 将这些依赖按主题
放入低优先级的普通资源字典，排除隐式控件样式和系统已有的导航资源。
只使用系统控件的 `System` 应用不会加载这份字典。

`Version1` 和 `Version2` 在创建首个控件前设置
`XamlControlsResources.ControlsResourcesVersion`，然后将字典插到
`Application.Resources.MergedDictionaries` 的开头。应用已有的直接资源和
后续合并的字典优先。重复激活只激活当前窗口。
WinUI 2.8.7 的[资源实现](https://github.com/microsoft/microsoft-ui-xaml/blob/v2.8.7/dev/dll/XamlControlsResources.cpp)
按线程记录版本。子窗口仅接收版本枚举，在自己的 UI 线程上初始化资源和元数据提供器。

## 控件范围

[控件声明](../crates/uwp-reactor/src/muxc/mod.rs) 提供 15 个 WinUI 2 控件，
其中 3 个与系统控件同名。下表列出主要接口。

| `muxc` 控件 | 能力 |
| --- | --- |
| `NavigationView`、`NavigationViewItem` | 侧栏和顶部导航、子项与展开状态、页脚集合、按标签选择和显示模式回调。受控选择跟踪菜单与页脚的直接子项。 |
| `ProgressRing` | `is_active`、`is_indeterminate`、`minimum`、`maximum`、`value` |
| `NumberBox` | 范围、步长、微调按钮、焦点引用和 `on_value_changed`。空值用 `Option<f64>::None` 表示。 |
| `InfoBar`、`InfoBadge` | 通知级别、内容、关闭事件和数字徽章。徽章值为 -1 时显示圆点。 |
| `Expander` | 标题、内容、展开状态回写、启用状态、内容内边距和局部资源覆盖 |
| `ImageIcon` | URI、文件、编码位图和 SVG，复用图片缓存 |
| `RadioButtons` | 字符串选项、列数和 `Option<usize>` 选中索引 |
| `PipsPager` | `number_of_pages`、`max_visible_pips`、从 0 开始的 `selected_page_index` 和 `on_selected_index_changed`，可与系统 `FlipView` 共享选中索引 |
| `BreadcrumbBar` | 字符串路径，`on_item_clicked` 返回点击项文本 |
| `ItemsRepeater` | `items`、`keyed_items` 或 `virtual_source`，放在有高度约束的 `ScrollViewer` 中按需实现行 |
| `TabView`、`TabViewItem` | 标签、内容、受控选择、添加、按键关闭与重排。动态列表使用 `keyed_tab_items` 保持身份。 |
| `TeachingTip` | 标题、副标题、首选位置、轻触关闭、操作和关闭回调 |

`WebView2` 需要额外评估 SDK、加载器和运行时部署，未包含在此 feature 中。
2.8.7 没有提供 `ScrollView`、`SelectorBar`、`SelectorBarItem`、
`SystemBackdropElement` 和 `TitleBar`。详见[系统端口对照表](tag101-uwp-port.md)。

`WindowVisuals::new().backdrop_material(true)` 会在窗口根视图外加一层原生
`Page`，并启用 WinUI 2 的 `BackdropMaterial.ApplyToRootOrPageBackground`。
根视图保持透明才能看到系统材质。系统决定材质可用性和回退色。
自定义标题栏可以使用 `uwp-reactor-toolkit` 的 `TitleBar`，或自行扩展
CoreApplicationView 的标题栏后，通过 `ElementRef<Grid>::request_set_title_bar`
指定拖动区域。

系统 `ComboBox::item_tooltips(true)` 给字符串项加上单行省略和悬停提示。
`Menu::placement`、`MenuItem::item_with_icon` 设置原生弹出菜单的方向和图标。
如需从菜单切换到输入框等内容，可将按钮的 `menu` 替换为 `flyout_with`，
在 `use_effect_guard` 中订阅 `observe_flyout_closed`，再调用
`request_show_flyout`。移除富内容弹出层会关闭它。

包清单声明的 URI 协议可以冷启动或再次激活窗口。运行时只处理激活，
不会解析或执行 URI 参数。系统预启动不会消耗首次启动回调。

## 打包与部署

[示例启动器](../examples/run.ps1) 的 `-WinUI2` 同时启用 Cargo feature 和框架依赖。
`-Resources` 只配置示例的启动选项。默认架构为 x64，可以通过 `-Arch arm64` 切换。
`-StageOnly` 只暂存，`-NoBuild` 只复用相同示例、架构、构建模式和资源版本下已暂存的二进制文件。
暂存目录为 `target/<target>/<profile>/samples/uwp-<sample>/<variant>/layout`，
其中 `<variant>` 为 `system`、`winui2-System`、`winui2-Version1` 或 `winui2-Version2`。
设置 `CARGO_TARGET_DIR` 可以替换 `target` 目录。

自有应用启用 feature 后，需要在包清单的 `Dependencies` 中增加以下依赖。
示例只修改[原始清单](../examples/Package.appxmanifest)的暂存副本。

```xml
<PackageDependency
    Name="Microsoft.UI.Xaml.2.8"
    MinVersion="8.2501.31001.0"
    Publisher="CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US" />
```

即使选择 `System`，启用 feature 的包仍需要匹配架构的框架。
启动器会检查本机已注册的框架，缺失时给出对应安装命令。以 x64 为例。

```powershell
Add-AppxPackage -Path .\.packages\Microsoft.UI.Xaml.2.8.7\tools\AppX\x64\Release\Microsoft.UI.Xaml.2.8.appx
```

## 验证

完成还原后，可以同时验证原有构建和扩展构建。

```powershell
cargo fmt --all -- --check
cargo test --workspace --target x86_64-pc-windows-msvc
cargo test --workspace --target x86_64-pc-windows-msvc --features winui2
cargo build --workspace --features winui2
cargo build --workspace --target aarch64-uwp-windows-msvc --features winui2
```

桌面测试覆盖声明契约、同名类型替换、属性和事件清除、选择、键重排与虚拟数据源。
在打包示例中验证激活、局部资源、明暗主题切换和子窗口关闭重开。
更多实现细节见[运行时架构](uwp-reactor-architecture.md)。
