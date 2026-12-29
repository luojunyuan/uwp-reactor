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

上游实现面向 WinUI 3 和 Windows App Runtime。当前工作区已通过编译、文档测试和 demo 构建检查，但尚未在本机启动 AppX。UWP 清单和运行时入口仍需在实际设备上验证。

验证命令：

```powershell
$env:GIT_CONFIG_GLOBAL = "NUL"
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace --no-run
cargo build -p demo-gallery
```
