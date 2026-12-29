# windows-rs 依赖固定

项目通过 `reference/windows-rs` Git submodule 使用 Microsoft `windows-rs`。当前固定到远端 `101` tag，对应提交如下：

- Tag 页面：[windows-rs/tree/101](https://github.com/microsoft/windows-rs/tree/101)
- Commit：[ac9f713f12ba61f08ad93636c7b5d602988b8320](https://github.com/microsoft/windows-rs/commit/ac9f713f12ba61f08ad93636c7b5d602988b8320)
- 提交说明：`Exclude Reactor API snapshot from package (#5519)`
- 提交时间：2026-11-30 12:02:41 -0600
- Submodule 路径：`reference/windows-rs`

验证固定版本：

```powershell
git -C reference/windows-rs rev-parse HEAD
# ac9f713f12ba61f08ad93636c7b5d602988b8320

git -C reference/windows-rs describe --tags --exact-match HEAD
# 101
```

更新这个依赖时，需要将 submodule checkout 到目标 tag，并在父仓库中提交 `reference/windows-rs` 的 gitlink 变更：

```powershell
git -C reference/windows-rs fetch --no-tags origin refs/tags/<tag>:refs/tags/<tag>
git -C reference/windows-rs checkout --detach <tag>
git add reference/windows-rs
```

## 101 版本迁移记录

项目代码已适配 tag `101` 的 windows-rs API。

- COM 初始化改用 `Win32_System_Com` 特性和 `windows::Win32::System::Com` 路径
- bindgen 配置移除了 101 版本不再提供的 `minimal` 和 `flat` 调用
- `Application` 组合实例创建改为使用 `Compose` 和 `IApplicationFactory`
- 事件回调和组件消息改为满足 101 版本要求的线程安全约束

验证命令：

```powershell
$env:GIT_CONFIG_GLOBAL = "NUL"
cargo fmt --all -- --check
cargo check --workspace
```

## CommunityToolkit Windows 子模块

项目还通过 `reference/Windows` 使用 CommunityToolkit Windows，固定在 `rel/8.3.261208` 分支。

- 仓库：[CommunityToolkit/Windows](https://github.com/CommunityToolkit/Windows)
- 分支：[rel/8.3.261208](https://github.com/CommunityToolkit/Windows/tree/rel/8.3.261208)
- 当前 commit `32904d10b9718a0f68bf2468465793c89a153088`
- 子模块路径：`reference/Windows`

验证固定版本：

```powershell
git -C reference/Windows rev-parse HEAD
# 32904d10b9718a0f68bf2468465793c89a153088

git -C reference/Windows branch --show-current
# rel/8.3.261208
```
