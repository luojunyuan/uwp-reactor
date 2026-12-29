# windows-reactor 迁移记录

`crates/uwp-reactor` 已完整迁入 `windows-rs` tag `101` 中的
`crates/libs/reactor` 实现。

源代码固定在：

- 源路径：`reference/windows-rs/crates/libs/reactor`
- 源 commit：`ac9f713f12ba61f08ad93636c7b5d602988b8320`
- 目标 crate：`crates/uwp-reactor`

迁移内容包括完整的声明层、组件系统、消息和任务支持、引用元素、窗口管理、WinUI 原生适配、事件队列、关系处理、虚拟化、通知区域图标、测试模块以及预生成绑定。

为接入当前 workspace，目标 crate 保留包名 `uwp-reactor`，并使用本地 windows-rs 依赖。新增的直接依赖包括 `windows-threading` 和 `windows-window`。源码文档和 API 快照中的 crate 名称已同步改为 `uwp_reactor`。

demo 迁移到完整声明 API 的差异已同步处理。文本变化事件使用 `Rc<str>`，复选框使用 `on_is_checked_changed`，并将可选布尔值转换为组件消息。

上游实现面向 WinUI 3 和 Windows App Runtime。当前工作区已通过编译、文档测试、demo 构建检查，并在本机通过 `winapp run` 启动 gallery。控件交互和长时间运行仍需在实际设备上继续验证。

示例迁移包括完整 gallery，以及 `reactor-counter`、`reactor-controlled`、`reactor-component-input` 和 `reactor-async-state`。gallery 的 AppX 清单使用 `Windows.FullTrustApplication`、`runFullTrust` 和 `Microsoft.WindowsAppRuntime.2` 依赖。packaged full-trust 入口在线程初始化时可能已经处于 MTA，reactor 会释放该 apartment 后重新初始化 STA，以满足 WinUI 要求。

验证命令：

```powershell
$env:GIT_CONFIG_GLOBAL = "NUL"
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace --no-run
cargo build -p demo-gallery
```
