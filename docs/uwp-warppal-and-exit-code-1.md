# UWP 启动时的 WarpPal 日志与关窗退出码 1

> 本文记录旧版 `demo-gallery` 的实验环境、日志和退出码。当前版本的目录、打包命令和启动流程见 [README](../README.md) 与[运行时架构](uwp-reactor-architecture.md)。

2026-12-28 · `uwp-reactor` 提交 `95e627a` · Windows 11 x64 · `demo-gallery`

**本次复现中，Gallery 正常显示首页，用户点击 × 后 Windows 记录了用户关闭。没有发现应用崩溃的证据。**
保留 UWP 默认生命周期。日常只想启动窗口时可以用 `--detach`。排查崩溃时应保留退出码，结合用户操作、异常和系统事件判断。

| 看到的现象 | 本次调查结果 | 开发和发布建议 |
| --- | --- | --- |
| 启动时两条 `warppal.cpp(783)`、`0x80004002` | DirectComposition 探测图形设备的 WARP 扩展接口，设备不支持该接口，初始化继续 | 首页能正常绘制时，无需修改布局或切换到软件渲染 |
| 点击 × 后 `App exited with code 1` | 直接读应用进程也得到 `1`。Rust、C# 和 C++/WinRT 均能复现 | 判断用户关闭要看生命周期证据。不要把所有 `1` 都视为正常 |
| `winapp run --detach` 返回 `0` | 工具在成功启动应用后返回，进程稍后关闭时仍返回 `1` | 适合交互式开发。自动化还要单独验证窗口和业务功能 |
| 从 Windows 启动本地 Release 后关闭 | 首页正常，窗口关闭，未见错误弹窗，未发现匹配的崩溃事件 | 普通用户不会看到 Visual Studio 或 `winapp` 的退出提示。已签名分发包仍需单独验收 |

## 1. 复现条件与项目代码

| 项目 | 调查时的配置 |
| --- | --- |
| 系统 | Windows 11 专业版 26H2，`10.0.26300.10251`，x64 |
| 工具 | `winapp 0.9.0`，Rust `nightly-2026-12-18`，目标 `x86_64-uwp-windows-msvc`。参见[工具链说明](uwp-rust-toolchain.md) |
| Rust 应用 | [demo-gallery 清单](../examples/demo-gallery/Package.appxmanifest)使用 `Windows.Universal`、`EntryPoint="XamlApp.App"`、`Microsoft.VCLibs.140.00` 和可选启动画面，未声明 `runFullTrust` |
| C# 对照 | 仓库外的 `App2UWP/App2UWP.csproj`，`UseUwp=true`，`net10.0-windows10.0.26100.0`，x64 Debug。`App.xaml.cs` 激活窗口，挂起处理只获取并完成 deferral |
| C++/WinRT 对照 | Windows SDK `10.0.26100.0` 编译的原生 UWP 样例。第一版只显示一个 `TextBlock`，第二版增加退出按钮和生命周期日志 |

### Rust 应用如何进入 UWP

1. [main.rs](../examples/demo-gallery/src/main.rs#L237-L239) 的 `main` 调用 `App::run_component::<Gallery>(())`。启动返回错误时，`expect` 会报告失败。
2. [app.rs](../crates/uwp-reactor/src/app.rs#L18-L20) 和 [native.rs](../crates/uwp-reactor/src/native.rs#L45-L47) 将调用交给运行时。
3. [lifecycle.rs](../crates/uwp-reactor/src/app/lifecycle.rs#L42-L72) 初始化 COM，创建应用初始化回调，调用 `Application::Start`。回调内通过 `Application::compose` 创建 UWP 应用。
4. [OnLaunched](../crates/uwp-reactor/src/app/lifecycle.rs#L97-L115) 首次启动时调用 [ApplicationRuntime::launch](../crates/uwp-reactor/src/native.rs#L49-L56)，创建组件、渲染内容并激活窗口。再次激活时复用已有窗口。

[布局页](../examples/demo-gallery/src/main.rs#L199-L220)使用 `StackPanel`。项目没有直接调用 `WarpPal`，也没有使用名为 `WrapPanel` 的布局控件。
[WindowHandle::close](../crates/uwp-reactor/src/window.rs#L12-L14) 封装了 `Window.Close()`，Gallery 没有把标题栏 × 绑定到它。检查入口和关闭相关代码，未发现显式返回 `1` 的逻辑。

### 复现命令

在仓库根目录打开 PowerShell，先关闭已运行的 Gallery，避免激活到旧实例。构建应用并准备三种模式共用的参数。

```powershell
cargo build -p demo-gallery
$galleryArgs = @(
    'run'
    '.\target\x86_64-uwp-windows-msvc\debug'
    '--manifest'
    '.\examples\demo-gallery\Package.appxmanifest'
    '--executable'
    'demo-gallery.exe'
)
```

每次从下表选择一条命令。记下 PID，等首页出现后点击 ×。记录退出码之前不要再运行其他外部命令。

| 目的 | PowerShell 命令 | 何时查看 `$LASTEXITCODE` |
| --- | --- | --- |
| 复现默认提示 | `winapp @galleryArgs` | 关窗且命令结束后 |
| 采集调试日志 | `winapp @galleryArgs --debug-output` | 命令结束后，同时记录工具输出的日志路径 |
| 只启动并取回 PID | `winapp @galleryArgs --detach` | 命令返回后立即查看，此时应用通常还在运行 |

首次报告的默认模式输出如下。这里两条消息之间有一段正常使用窗口的时间。

```text
demo-gallery_jta9rcnza11my launched (PID: 38744)
App exited with code 1. Rerun with --debug-output for exception details.
```

`winapp` 在等待到非零退出码时会建议打开诊断输出。这句通用提示本身没有确认发生了异常，参见 [winapp CLI 对该提示的说明](https://github.com/microsoft/winappCli/issues/888)。
`--debug-output` 会附加调试器，捕获调试字符串和首次机会异常。采集时不要同时附加 Visual Studio 或使用 `--detach`。

## 2. 为什么启动时有两条 WarpPal 日志

### 先确定发生时间

原始文件为 `%TEMP%\winapp-dumps\debug-19508-20261228-144333.log`。以下保留了定位需要的地址、线程、行号和 HRESULT。

```text
[Debug] onecoreuap\windows\frameworkudk\warppal.cpp(783)\Microsoft.Internal.WarpPal.dll!00007FF8CFBEEFBC: (caller: 00007FF8D0EE9D25) ReturnHr(1) tid(2a94) 80004002 不支持此接口
[Debug] onecoreuap\windows\frameworkudk\warppal.cpp(783)\Microsoft.Internal.WarpPal.dll!00007FF8CFBEEFBC: (caller: 00007FF8D0EE9D25) ReturnHr(2) tid(2a94) 80004002 不支持此接口
```

再次启动 PID `10180`，窗口仍在运行时，日志已经包含这两行。UI 自动化能读取 `UWP Reactor Gallery`、导航按钮和 `Counter value: 0`。
点击 × 后进程退出，文件没有新增内容。只显示一个 `TextBlock` 的 C++/WinRT 样例也有同样两行，关闭时另有一条 `Suspending`。

`ReturnHr(1)`、`ReturnHr(2)` 对应两条返回失败 HRESULT 的诊断记录。两条记录的调用位置和线程相同，实际 HRESULT 都是 `0x80004002`。
括号里的数字与进程退出码无关。现有证据只定位到同一处探测出现两次，没能确定上层分别为何发起这两次调用。

### 从日志地址定位图形设备初始化

[WARP](https://learn.microsoft.com/en-us/windows/win32/direct3darticles/directx-warp) 是 DirectX 的软件光栅化器，可以用 CPU 完成图形渲染。
本机加载的 `Microsoft.Internal.WarpPal.dll` 来自 `%SystemRoot%\System32`。利用模块基址、导入表和匹配的微软公开符号，得到以下关系。

```text
dcomp.dll!DirectComposition::CDxDevice::Initialize
    → Microsoft.Internal.WarpPal.dll!WarpPalCreateExtensionFactory
        → IUnknown::QueryInterface(IWarpPrivateAPI)
            → 0x80004002 (E_NOINTERFACE)
    → 调用者检查 HRESULT，失败分支继续初始化
```

这是对本机二进制和日志的定位结果。日志保留了返回地址，没有记录整条实时线程调用栈。
[QueryInterface](https://learn.microsoft.com/en-us/windows/win32/api/unknwn/nf-unknwn-iunknown-queryinterface%28refiid_void%29) 使用
[`E_NOINTERFACE`](https://learn.microsoft.com/en-us/windows/win32/com/com-error-codes-1) 表示对象未提供所请求的接口。这里失败的是一次可选扩展查询，后续窗口和控件仍能正常显示。

### 硬件设备与 WARP 设备对照

分别用 `D3D11CreateDevice` 创建 `D3D_DRIVER_TYPE_HARDWARE` 和 `D3D_DRIVER_TYPE_WARP` 设备。
对两个对象都查询标准接口 `ID3D11Device`，再查询本机符号定位到的 `IWarpPrivateAPI`，取得的接口在实验后释放。

| 操作 | 硬件设备 | WARP 软件设备 |
| --- | --- | --- |
| 创建设备 | `S_OK` | `S_OK` |
| 返回的功能级别 | `0xB000`（11.0） | `0xB000`（11.0） |
| 查询 `ID3D11Device` | `S_OK` | `S_OK` |
| 查询 `IWarpPrivateAPI` | `0x80004002` | `S_OK` |

硬件设备创建成功的同时，查询 WARP 专用接口可以得到与日志完全相同的错误。
这个实验验证了接口支持差异，无法据此确定 Gallery 每次调用使用的具体设备，也不能推断 GPU 故障。
`IWarpPrivateAPI` 是系统内部接口，生产代码不应依赖它。

## 3. 谁返回了退出码 1

### 关窗对照实验

先确认窗口和页面已经显示，再点标题栏 ×。对直接启动的实例，先取得对应 PID 的进程句柄，等待进程结束后用
[GetExitCodeProcess](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getexitcodeprocess) 读取终止状态。
这样可以独立核对 `winapp` 或 Visual Studio 的输出。

| 应用及操作 | 样例 PID | 结果 |
| --- | --- | --- |
| Rust Debug，普通 `winapp run`，点击 × | `39044` | `winapp` 提示退出码 `1`，命令也返回 `1` |
| Rust Debug，`--debug-output`，点击 × | `10180` | 进程退出码 `1`，命令返回 `1`，关窗时日志无新增 |
| Rust Debug，`--detach`，点击 × | `39332` | 启动命令先返回 `0`，随后读到应用进程退出码 `1` |
| Rust Release，从 Windows Shell 启动，点击 × | `35508` | 进程退出码 `1`，本次约 82 ms 后结束，没有观察到错误弹窗 |
| C# `App2UWP`，Visual Studio 调试 | `10208` | 开发者提供的输出显示 `1 (0x1)` |
| C# `App2UWP`，从 Windows Shell 直接启动，点击 × | `25636` | 脱离 Visual Studio 和 `winapp`，进程退出码仍为 `1` |
| C++/WinRT 单个 `TextBlock`，点击 × | `38340` | 记录 `Suspending` 后进程退出码为 `1` |

同一台机器上，换语言、去掉 Gallery 的布局逻辑、改用系统启动，结果都一致。以上只覆盖**页面已经正常显示，随后由用户关闭**的情形。

### Windows 如何区分最小化与用户关闭

使用 `IPackageDebugSettings` 的 [RegisterForPackageStateChanges](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ipackagedebugsettings-registerforpackagestatechanges)
订阅包状态，再用 [GetPackageExecutionState](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ipackagedebugsettings-getpackageexecutionstate) 和进程句柄交叉检查。
以下为同一 Rust 实例（PID `27336`）先最小化、还原，再发送系统关闭命令的记录。时间从最小化操作附近起算，仅用于展示先后顺序。

| 相对时间 | 观察结果 |
| ---: | --- |
| 0 ms | 应用处于 `Running`，发起最小化 |
| 25 ms | 收到 `Suspending` |
| 58 ms | 收到 `Suspended`，原进程仍然存活 |
| 92 ms | 还原后收到 `Running`，沿用同一 PID |
| 983 ms | 再次确认 `Running`，向应用框架窗口发送 `SC_CLOSE` |
| 989 ms | 收到 `Suspending` |
| 1015 ms | 进程句柄已发出结束信号，读取退出码为 `1` |
| 1036 ms | 包状态查询返回 `Unknown` |

C# 实例（PID `13432`）也在系统关闭命令后收到 `Suspending`，随后进程以 `1` 结束。
关窗这一路没有采样到单独的 `Suspended` 通知。微软的 [UWP 生命周期说明](https://learn.microsoft.com/en-us/windows/uwp/launch-resume/app-lifecycle)
描述了用户关闭后系统先挂起、再终止应用的流程。表格只列实际捕获的状态。

还有一项独立证据。上次关闭 Rust Gallery 后，使用相同包标识启动的最小 C++/WinRT 窗口显示 `PreviousExecutionState = 4`。
按 [ApplicationExecutionState 枚举](https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.activation.applicationexecutionstate)，
这里的 `4` 表示 `ClosedByUser`。这个值描述上次运行如何结束，和 Win32 进程退出码 `1` 属于不同的接口。

### 为什么这个值恰好是 1

本机 `psmsrv.dll` 属于 Windows 进程状态管理器（Process State Manager，PSM）。
用匹配的公开符号核对本机二进制，可以看到以下调用关系。

```text
psmsrv.dll!PsmpChangeApplicationState
    → PsmpTerminateJobObject
        → NtTerminateJobObject(JobHandle, ExitStatus = 1)
```

Windows 可以用 Job Object 管理一组进程。[TerminateJobObject 文档](https://learn.microsoft.com/en-us/windows/win32/api/jobapi2/nf-jobapi2-terminatejobobject)
说明，终止作业时传入的退出码会用于其中的进程和线程。因此即使应用代码没有返回 `1`，外部观察者也可能读到这个值。

**证据边界**　本机存在这条将 `1` 传给终止操作的系统路径，且它能解释上述实测结果。
本次尝试采集 `Microsoft-Windows-ProcessStateManager` 的 ETW 跟踪时，系统拒绝了当前账户的访问。
尚未取得能把具体 PID、关窗操作和该系统调用直接关联起来的动态跟踪。不能据此断言每个 UWP 应用在所有 Windows 版本上都会返回 `1`。

### 主动调用退出 API 的结果

在独立的 C++/WinRT 测试窗口中，记录挂起、应用退出、窗口关闭、`Application::Start` 返回以及 `atexit` 等位置。
下表只列每次实际收集到的关键事件。

| 实验 | 日志或调用结果 | 最终观察 |
| --- | --- | --- |
| 注册 `ApplicationView.Consolidated`，设置为用户关闭时调用 `Application.Exit`，然后点击 × | 记录已启用回调及 `Suspending`，没有记录到 `Consolidated` | 退出码 `1`，没有证据表明执行了该回调内的退出调用 |
| 按钮直接调用 `Application.Current.Exit()` | 方法返回，依次记录 `CoreApplication.Exiting`、`Xaml.Window.Closed`、`CoreWindow.Closed` | 退出码 `1` |
| 按钮直接调用 `CoreApplication.Exit()` | 方法返回，记录 `CoreApplication.Exiting`、`Xaml.Window.Closed` | 退出码 `1` |
| 按钮直接调用 `Window.Current.Close()` | 自动化调用收到 `0x8000000E`，窗口仍在，调试日志出现首次机会异常 | 随后另点 × 才退出，最终的 `1` 不能算作 `Window.Close()` 成功的结果 |

这些实验没有记录到 `Application::Start` 返回或 `atexit` 标记。该结果仅针对有这些标记的原生测试程序。
没有直接跟踪 Rust `main` 的返回点。涉及数据保存时，应在应用运行和挂起阶段处理，不能只等进程退出时再写入。

## 4. `--detach` 改变了什么

默认模式下，`winapp` 启动应用并等待它结束。应用退出后，工具可以报告进程退出码。
加上 `--detach` 后，工具确认启动成功便打印 PID、交还命令行。此时窗口还在运行，工具不会继续等待关窗。
详见 [winapp CLI 命令说明](https://github.com/microsoft/winappCli/blob/main/docs/usage.md)。

```text
默认模式      winapp 启动 → Gallery 运行 → 用户关窗 → 进程退出 1 → winapp 返回 1
--detach     winapp 启动 → winapp 返回 0
                          Gallery 继续运行 → 用户关窗 → 进程退出 1
```

在 PowerShell 中，`$LASTEXITCODE` 记录最近一条外部命令的退出码。使用 `--detach` 后的 `0` 只证明启动命令成功，
无法证明首屏已绘制或后续没有崩溃。可以在上述 `--detach` 命令之后运行以下代码，独立观察应用进程。
输入工具打印的 PID，等看到提示后再关闭窗口。

```powershell
$galleryId = [int](Read-Host '输入 winapp 打印的 Gallery PID')
$gallery = Get-Process -Id $galleryId -ErrorAction Stop
if ($gallery.ProcessName -ne 'demo-gallery') {
    throw 'PID 与 demo-gallery 不匹配'
}
$null = $gallery.Handle
Write-Host '现在点击 Gallery 标题栏的关闭按钮'
if ($gallery.WaitForExit(60000)) {
    $gallery.ExitCode
} else {
    Write-Host '60 秒内进程尚未退出'
}
```

日常交互可以使用 `--detach`。排查启动失败时先保留原始返回值，再用 `--debug-output` 收集日志。
自动化测试还需要检查目标 PID、窗口内容及预期交互，避免让启动命令的成功掩盖真正的故障。

## 5. Release 验证与发布影响

### 本地 Release 实测

```powershell
cargo build --release -p demo-gallery --locked --offline
```

本次构建成功。`--offline` 依赖本机已有的工具链、`rust-src` 和依赖缓存。
构建产物为 `target\x86_64-uwp-windows-msvc\release\demo-gallery.exe`，大小 135,680 字节，
SHA-256 为 `E4B297960E29613DA3B22C4C6B958BB13A2EB1CDE6D3EF5FDDFE93D4F6541F15`。该值只用于核对这一次构建。

1. 在临时目录准备独立测试清单与资源，包名为 `UwpReactor.ExitProbe.F673`，架构为 `x64`，入口仍为 `XamlApp.App`。保留原有 Debug 注册。
2. 使用 `winapp run` 直接读取 Cargo 的 Release 目录，指定临时清单、`--executable demo-gallery.exe`、独立的 `--output-appx-directory` 和 `--no-launch`。核对注册后的 EXE 与原始输出一致。
3. 从 Windows Shell 按测试包的应用标识启动，无调试器附加。通过 UI 自动化核对进程路径、首页标题、导航按钮、计数器和输入预览。
4. 调用该窗口标题栏的系统关闭按钮。窗口消失，进程退出码为 `1`。未看到系统错误弹窗。
5. 在本次测试时间范围内筛选 Windows 应用程序日志的 `Application Error`（1000）、`Windows Error Reporting`（1001）和 `.NET Runtime`（1026），未发现匹配事件。

调试字符串通常发往调试器，参见 [OutputDebugStringW](https://learn.microsoft.com/en-us/windows/win32/api/debugapi/nf-debugapi-outputdebugstringw)。
从开始菜单启动时，用户不会看到开发工具控制台的 `App exited with code 1`。
如果将来另写启动器或接入退出监控，应把用户主动关闭、启动失败和运行时异常区分开，避免仅凭非零退出码给用户弹窗。

**验收范围**　本次使用的是本地开发注册的 x64 Release 构建。尚未验证签名 MSIX、商店安装、其他系统版本或 ARM64 设备。
发布前应对实际交付包重复启动、交互、最小化还原、关窗和重新启动测试，并核对崩溃报告。

### 单独记录一次真正的启动失败

制作测试包时，先把 EXE 手工复制到临时目录，再从该目录注册。Windows 在 COM 激活阶段失败，应用没有进入首页。
`Microsoft-Windows-TWinUI/Operational` 记录事件 5961，系统日志 `DistributedCOM` 记录事件 10001，错误值 `2147942593` 即
`0x800700C1`，对应 Win32 [`ERROR_BAD_EXE_FORMAT`（193）](https://learn.microsoft.com/en-us/windows/win32/debug/system-error-codes--0-499-)。
将临时清单从 `neutral` 改成显式 `x64` 后仍能复现。

| 核对对象 | PowerShell 文件长度与哈希 | 独立进程读取的字节与文件头 |
| --- | --- | --- |
| Cargo 原始输出 | 135,680 字节，哈希前缀 `E4B297960E29613` | 135,680 字节，`MZ` |
| 手工复制的临时 EXE 和由它注册的副本 | 显示与原始输出相同 | 136,704 字节，前两字节 `18 1B`，哈希前缀 `50F42B2F816B94B` |
| 从 Cargo 输出目录直接注册的 EXE | 使用同一次 Release 构建 | 135,680 字节，`MZ`，哈希与原始输出一致，能够启动 |

各工具读取临时副本的结果存在差异，原因未确定。直接使用 Cargo 输出目录注册解决了本次激活失败。
出现类似情况时应先核对实际注册路径、文件头、架构、长度和哈希。激活失败发生在程序运行之前，`--detach` 无法修复文件格式问题。

## 6. 处理决策与排查顺序

本次保留框架默认行为，不改应用入口、布局、图形设备选择或清单权限。

| 候选方案 | 评估 |
| --- | --- |
| 强制 WARP 软件渲染 | 可能失去硬件加速。仅为消除接口探测日志而改变渲染方式没有收益 |
| 全局过滤 `0x80004002` 或屏蔽调试输出 | 可能隐藏其他组件真正需要的接口查询失败。应结合模块、位置和后续行为判读 |
| 用 [Application.Exit](https://learn.microsoft.com/en-us/uwp/api/windows.ui.xaml.application.exit) 或 `CoreApplication.Exit` 替代系统关闭 | 测试程序中两种方式的退出码仍为 `1` |
| 在 `Suspending` 中强制 `exit(0)` | 最小化也会触发挂起，会破坏恢复和状态保存 |
| 拦截 [CloseRequested](https://learn.microsoft.com/en-us/uwp/api/windows.ui.core.preview.systemnavigationmanagerpreview.closerequested?view=winrt-19041) | 需要 [`confirmAppClose` 受限能力](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/app-capability-declarations)。本机可拦截关闭，配合强制退出可得到 `0`，见下节的清理与发布限制 |
| 强制终止进程、修改系统 DLL 或把所有非零值改写成 `0` | 可能中断清理、干扰系统维护或掩盖异常，均未采用 |

后续若增加框架生命周期支持，可提供挂起时保存状态、恢复时重建资源、未处理异常诊断等能力。这些是建议，本次没有实现。

再次遇到类似现象时，按发生阶段判断。

1. **应用未显示首页**　先核对包注册、EXE 路径和系统激活事件，保留 HRESULT。出现 `0x800700C1` 时优先检查实际加载的文件。
2. **首页正常，只有相同的 WarpPal 记录**　核对模块、调用位置和 HRESULT。出现黑屏、花屏或设备创建失败时，继续追查图形设备和后续异常。
3. **用户点击 × 后结束**　结合关窗操作、挂起通知、下次激活的 `PreviousExecutionState` 和崩溃记录判断。仅有 `Suspending` 也可能是最小化。
4. **无人关窗却自行退出，或出现错误弹窗**　保留 PID、时间、`--debug-output` 日志、异常堆栈和转储。排查 Rust panic、未处理异常及 Windows 错误报告，不能套用本次关窗结论。

## 7. confirmAppClose 拦截实验

在本机用独立包标识注册了 C++/WinRT 测试程序和 Rust Gallery 的隔离副本。原项目源码和 Debug 注册保持不变。
测试清单增加受限能力声明，保留原有的命名空间和能力。

```xml
xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"

<Capabilities>
  <rescap:Capability Name="confirmAppClose" />
</Capabilities>
```

同时将 `rescap` 加入清单的 `IgnorableNamespaces`。在窗口激活后，通过
`SystemNavigationManagerPreview.GetForCurrentView()` 注册 `CloseRequested`。
微软说明，应用需要拥有该能力才能收到事件。缺少能力时，注册处理器也不会收到回调。
事件还有可见窗口等适用条件，详见 [CloseRequested 文档](https://learn.microsoft.com/en-us/uwp/api/windows.ui.core.preview.systemnavigationmanagerpreview.closerequested?view=winrt-19041)。

| 操作 | 实测结果 |
| --- | --- |
| C++/WinRT 收到事件，允许系统继续关闭 | 日志包含 `CloseRequested`、`Suspending`，进程退出码为 `1` |
| C++/WinRT 设置 `Handled(true)` 后调用 `Application.Exit()` | 记录到 `CoreApplication.Exiting`、`Window.Closed`，进程退出码仍为 `1` |
| C++/WinRT 设置 `Handled(true)` 后调用 `ExitProcess(0)` | 进程及 `winapp` 均返回 `0`。日志未记录上述关闭回调 |
| Rust Gallery Debug，设置 `Handled(true)` 后调用 `std::process::exit(0)` | `GetExitCodeProcess` 和 `winapp` 均读到 `0` |
| Rust Gallery Release，从 Windows Shell 启动后执行相同操作 | 首屏显示正常，点击 × 后进程退出码为 `0` |

Rust 测试副本在 `build.rs` 中加入 `Windows.UI.Core.Preview.rdl`，在投影中加入
`SystemNavigationManagerPreview`、`ISystemNavigationManagerPreview.CloseRequested` 和
`ISystemNavigationCloseRequestedPreviewEventArgs.Handled`。在 `OnLaunched` 中注册并保存事件撤销器。
下方是实验回调的核心逻辑，省略了注册和撤销器的保存。

```rust
let navigation = SystemNavigationManagerPreview::GetForCurrentView()?;
let revoker = navigation.cast::<ISystemNavigationManagerPreview>()?.CloseRequested(|_, args| {
    if let Some(args) = args.as_ref() {
        if args.SetHandled(true).is_ok() {
            std::process::exit(0);
        }
    }
})?;
```

**发布限制**　[Rust 的 exit 文档](https://doc.rust-lang.org/std/process/fn.exit.html)说明，`std::process::exit` 不运行当前线程或其他线程栈上的析构函数。
应用需要保存的数据、后台任务和资源清理可能因此被跳过。`0` 仅说明指定了退出码。
此外，`confirmAppClose` 属于受限能力，Microsoft Store 提交可能需要审批。
本机开发注册成功，尚未验证商店审批和签名包分发。

建议保持默认关窗行为。若产品确实需要在关闭前确认或保存数据，可以评估此能力，
通过事件处理必要的保存工作并遵守 deferral 的完成要求。仅为让退出码变成 `0` 而强制退出，
会引入资源清理风险。本次实验没有把该逻辑合入框架。

## 附录 A　符号定位记录

用 DLL 的 PE 调试目录核对 PDB 的 GUID 和 Age，从[微软公开符号服务器](https://learn.microsoft.com/en-us/windows-hardware/drivers/debugger/microsoft-public-symbols)获取匹配的 PDB，再通过 DbgHelp 解析地址。
下面的相对虚拟地址（RVA）只适用于本次二进制。复查时应使用目标进程当次加载的模块基址，不能跨版本照搬地址。

| 模块 | PDB GUID（Age 均为 1） | 对应位置 |
| --- | --- | --- |
| `Microsoft.Internal.WarpPal.dll` | `E2AF68F0-610E-E4E5-0D7C-DF8163C8A9CF` | `0xEFBC` 对应 `WarpPalCreateExtensionFactory + 0xBC` |
| `dcomp.dll` | `EA3880C9-E7AA-DA42-A94B-C92910723314` | `0x99D25` 对应 `DirectComposition::CDxDevice::Initialize + 0x285` |
| `psmsrv.dll` | `4716E0DF-70D2-B558-143A-031256DFC016` | `0x1569D` 位于 `PsmpChangeApplicationState`，`0x1F994` 位于 `PsmpTerminateJobObject + 0x100` |

```text
WarpPal 日志地址   0x00007FF8CFBEEFBC - 0x00007FF8CFBE0000 = 0xEFBC
dcomp 调用返回地址 0x00007FF8D0EE9D25 - 0x00007FF8D0E50000 = 0x99D25
```

- `dcomp.dll` 的导入表包含 `WarpPalCreateExtensionFactory`。调用返回后检查 HRESULT，失败时继续走另一条初始化路径。
- `WarpPal` 的符号包括 `ComPtr<IWarpPrivateAPI>` 和 `wil::details::in1diag3::Return_Hr`。本次查询的接口 IID 为 `F13EBCD1-672C-4F8B-A631-9539CA748D71`。
- `psmsrv.dll` 的导入表和调用点表明 `PsmpTerminateJobObject` 存在传入 `1` 的终止路径。若需确认具体关窗调用，可在具备相应权限的测试环境中采集 PSM 与进程退出事件，对齐 PID、时间和调用栈。

## 附录 B　原始记录索引

调试文件位于调查机器的 `%TEMP%\winapp-dumps\`。文件名用于回溯现场，临时目录可能被系统清理。关键内容已摘录在正文。

| 日志文件 | 用途 |
| --- | --- |
| `debug-19508-20261228-144333.log` | 最初提供的两条 WarpPal 记录 |
| `debug-10180-20261228-144743.log` | Rust Gallery 关窗前后比较 |
| `debug-38340-20261228-145508.log` | C++/WinRT 单文本控件，关闭时记录 `Suspending` |
| `debug-33484-20261228-150912.log` | 启用 `Consolidated` 处理后的系统关闭 |
| `debug-17724-20261228-150931.log` | `Application.Exit()` |
| `debug-18600-20261228-150933.log` | `CoreApplication.Exit()` |
| `debug-9700-20261228-150936.log` | `Window.Close()` 的首次机会异常，以及随后点击 × 的挂起记录 |

测试完成后已注销独立测试包、清理临时样例及符号文件，保留原有 Gallery Debug 和 C# 对照应用的开发注册。
