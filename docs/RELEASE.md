# 发布准备与 Windows 安装包

> 状态：发布准备中（1.0.0）
> 适用范围：Windows 10 / 11 桌面
> 上游：[ACCEPTANCE.md](ACCEPTANCE.md)、[TESTING.md](TESTING.md)、[PLATFORM.md](PLATFORM.md)

本文记录 V1 发布前的版本、构建、安装验证与手动冒烟清单。只有完成本文检查项，才能把 `ACCEPTANCE.md` 的复选框勾为已完成。

## 1. 版本号

发布版本统一写在以下位置，三处必须一致：

- `package.json` 的 `version`
- `src-tauri/Cargo.toml` 的 `[package] version`
- `src-tauri/tauri.conf.json` 的 `version`

`src-tauri/Cargo.lock` 由 Cargo 自动更新。当前发布准备版本为 **1.0.0**。

项目自身许可证为 **GPL-3.0-only**；允许商业使用、修改、收费销售与再分发，但对外分发本项目或其衍生作品时须遵守 GPLv3 的源码提供、版权与许可声明义务，不允许闭源分发。版本与许可证信息同时写入 `package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json` 与根目录 `LICENSE`（安装包内使用 `src-tauri/LICENSE`）。

## 2. 发布前门禁

在仓库根目录执行：

```powershell
pnpm typecheck
pnpm lint
pnpm test
pnpm build
pnpm check:theme
pnpm check:structure
pnpm check:layers
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

CI 的 `quality` workflow 已启用 `STRICT_STRUCTURE=1` 与 `STRICT_LAYERS=1`，结构或层错误会阻断构建。

## 3. 构建安装包

```powershell
pnpm tauri build
```

产物位置：

```text
src-tauri/target/release/bundle/
  msi/Ripple_1.0.0_x64_en-US.msi
  nsis/Ripple_1.0.0_x64-setup.exe
```

当前 `tauri.conf.json` 的 `bundle.targets` 为 `all`，在 Windows 上会尝试生成 MSI 与 NSIS 安装包。构建机需要可下载 Tauri 的 WiX / NSIS 工具；首次构建时间较长。

**2026-12-12 当前环境结果**：`pnpm tauri build --no-bundle` 成功，生成 `src-tauri/target/release/ripple.exe`；完整 `pnpm tauri build` 在下载 WiX 时因网络超时失败，MSI / NSIS 安装包尚未产出。需要在可访问 GitHub Release 的构建机或配置本地 WiX / NSIS 后重试。

### 3.1 Inno Setup 7 品牌化安装包（Windows）

在 Inno Setup 7.2+ 环境中可生成全屏水墨风格的品牌安装程序（验证环境：Inno Setup 7.2.0-preview-1，位于 `C:\Program Files\Inno Setup 7\`，也可用环境变量 `INNO_SETUP_ISCC` 指定 `ISCC.exe`）。安装脚本使用 Inno Setup 7 的 `WizardBackImageFile` 与 `stellar` 自定义样式，Inno Setup 6 无法编译。

```powershell
pnpm installer
# 复用已有 src-tauri/target/release/ripple.exe，仅重新编译安装包：
node scripts/build-installer.mjs --skip-build
```

产物位置：

```text
build/installer/Ripple_1.0.0_x64-setup.exe
```

- 安装向导使用全窗水墨背景（用户提供的背景图合成）、项目 R 形丝带 logo、宣白与墨色文字；欢迎页与完成页展示大 logo，内页右上角展示小 logo。
- 当前用户安装，默认目录 `%LOCALAPPDATA%\Programs\Ripple`，无需管理员权限；创建开始菜单快捷方式、可选桌面快捷方式和卸载入口。
- 安装包内包含 `ripple.exe`、`LICENSE.txt`（GPLv3 全文）与 `THIRD_PARTY_NOTICES.md`。
- 安装前检测 WebView2 Runtime，缺失时提示并打开微软官方下载页面。
- 卸载保留用户资料库数据。
- 脚本与资源位置：`src-tauri/installer/Ripple.iss`、`src-tauri/installer/assets/`（说明见 `src-tauri/installer/README.md`）。
- 界面采用 `WizardStyle=modern stellar excludelightcontrols hidebevels`；为了在深色背景上保持可读性，协议页单选按钮与准备安装摘要通过脚本显式设置文字/背景色，任务页与安装进度等保留原生控件样式。
- 安装包尚未代码签名；安装、覆盖升级、卸载与高 DPI 真机冒烟仍需在干净 Windows 环境完成并记录到 `docs/validation/`。

## 4. 安装、升级与卸载验证

1. 在干净的 Windows 用户环境安装 `Ripple_1.0.0_x64-setup.exe`。
2. 启动应用，确认首次启动创建本地资料库、首页可加载、无 WebView2 缺失错误。
3. 导入至少一个 EPUB、PDF、TXT、Markdown，确认资料库托管与阅读正常。
4. 关闭应用后重新启动，确认书籍、进度、写作章节仍在。
5. 保留原有数据，安装同一安装包覆盖升级，确认数据库 migration 正常、数据不丢失。
6. 通过“设置 → 备份与恢复”创建完整备份，修改一条数据后恢复，确认重启后回到备份状态。
7. 通过 Windows“应用和功能”卸载，确认程序被移除；按产品策略保留用户资料库并提示路径。
8. 确认安装包内包含 `LICENSE`（GPLv3 全文）与第三方声明，About / 设置页可查看许可证信息。

## 5. 手动冒烟清单

自动化测试不能替代 WebView 真机验证。每次发布前至少检查：

### 阅读器

- 导入 EPUB / PDF / TXT / Markdown，打开并翻页。
- 切换章节、保存并恢复进度、添加书签。
- 高亮、批注、摘录、阅读笔记、来源回溯。
- 阅读器内搜索、阅读尺、自动滚动、段落模式、RSVP。
- 独立阅读窗、伴读窗、全局快捷键。
- 浅色、深色与至少一套皮肤；100% / 125% / 150% / 175% 缩放无横向溢出。

### 写作

- 新建作品、分卷、章节，输入并等待自动保存。
- 切换章节 / 关闭窗口 / 失焦时内容不丢失。
- 版本快照、全文预览、对比与恢复。
- 导入 TXT / Markdown / EPUB / DOCX，追加到现有作品。
- 导出单章 TXT / Markdown / DOCX，导出整本 Markdown / DOCX / EPUB。
- 角色、伏笔、大纲、备忘录、统一回收站。
- 写作台在 100%–175% 缩放与三种主题下可用。

### 搜索与数据

- 全局搜索命中书籍、章节、写作正文、备忘录、角色、摘录、笔记。
- 1–2 字与 3 字以上中文查询都能返回结果。
- 完整备份、自动备份、章节快照；恢复前校验、恢复后重启。
- 数据库 migration 在新安装与升级场景均成功。

### 窗口与平台

- 自绘标题栏拖动、双击最大化、最小化 / 最大化 / 关闭。
- 最小窗口 960×640 下核心页面不重叠。
- 当前仅支持 Windows 桌面；不检查 macOS / Linux / 移动端。

## 6. 已知限制

- 项目采用 **GPL-3.0-only**：允许商业使用、修改、收费销售与再分发，但对外分发衍生作品时须遵守 GPLv3 的源码提供、版权与许可声明义务；不允许闭源分发。第三方依赖仍保持宽松许可审计，见 [ADR 0016](ADR/0016-license-policy-gpl.md)。
- 当前只支持 Windows 10 / 11，不承诺其他平台。
- 安装包未签名；正式分发前需要代码签名与 SmartScreen 评估。
- 未接入自动更新（`tauri-plugin-updater`）。
- 备份为全量 ZIP；加密、增量备份与单章快照恢复 UI 尚未实现。
- 知识卡片与通用关系按 [ADR 0012](ADR/0012-knowledge-cards-deferred.md) 延后到 V1 之后。
- 系统级人工冒烟与安装 / 升级 / 卸载验证仍需在发布前实际执行并记录到 `docs/validation/`。
