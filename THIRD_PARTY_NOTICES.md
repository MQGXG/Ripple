# 第三方软件声明

> 状态：1.0.0 直接依赖清单（发布准备）
> 相关策略：[docs/ADR/0005-dependency-policy.md](docs/ADR/0005-dependency-policy.md)
> 传递依赖清单仍应在正式发版前用 `license-checker` / `cargo-about` 生成并随安装包提供。

Ripple 观澜 使用以下开源软件。各组件的版权归其作者所有，按各自许可证分发。

> 本项目自身代码采用 **GPL-3.0-only**；本文件只列出第三方组件与许可证义务。

## 生成方式

```powershell
# 前端（包含传递依赖）
pnpm dlx license-checker --summary
pnpm dlx license-checker --json > build/licenses-frontend.json

# Rust（包含传递依赖）
cargo install cargo-about
cargo about generate about.hbs > build/licenses-rust.html
```

## 前端直接依赖

| 组件 | 版本 | 许可证 | 项目地址 |
|---|---|---|---|
| Vue | 3.5.x | MIT | https://github.com/vuejs/core |
| Vue Router | 4.5.x | MIT | https://github.com/vuejs/router |
| Pinia | 3.x | MIT | https://github.com/vuejs/pinia |
| Tauri API | 2.x | MIT OR Apache-2.0 | https://github.com/tauri-apps/tauri |
| Tauri Dialog Plugin | 2.9.x | MIT OR Apache-2.0 | https://github.com/tauri-apps/plugins-workspace |
| Tauri Global Shortcut Plugin | 2.4.x | MIT OR Apache-2.0 | https://github.com/tauri-apps/plugins-workspace |
| TipTap | 3.35.x | MIT | https://github.com/ueberdosis/tiptap |
| epub.js | 0.3.93 | BSD-2-Clause | https://github.com/futurepress/epub.js |
| PDF.js | 5.7.x | Apache-2.0 | https://github.com/mozilla/pdf.js |
| Zod | 4.6.x | MIT | https://github.com/colinhacks/zod |
| Tailwind CSS | 4.x | MIT | https://github.com/tailwindlabs/tailwindcss |

## Rust 直接依赖

| 组件 | 版本 | 许可证 | 项目地址 |
|---|---|---|---|
| Tauri | 2.x | MIT OR Apache-2.0 | https://github.com/tauri-apps/tauri |
| tauri-build | 2.x | MIT OR Apache-2.0 | https://github.com/tauri-apps/tauri |
| tauri-plugin-dialog | 2.x | MIT OR Apache-2.0 | https://github.com/tauri-apps/plugins-workspace |
| tauri-plugin-global-shortcut | 2.x | MIT OR Apache-2.0 | https://github.com/tauri-apps/plugins-workspace |
| SQLx | 0.8.x | MIT OR Apache-2.0 | https://github.com/launchbadge/sqlx |
| Serde / serde_json | 1.x | MIT OR Apache-2.0 | https://github.com/serde-rs/serde |
| Tokio | 1.x | MIT | https://github.com/tokio-rs/tokio |
| UUID | 1.x | MIT OR Apache-2.0 | https://github.com/uuid-rs/uuid |
| Chrono | 0.4.x | MIT OR Apache-2.0 | https://github.com/chronotope/chrono |
| SHA-2 | 0.10.x | MIT OR Apache-2.0 | https://github.com/RustCrypto/hashes |
| hex | 0.4.x | MIT OR Apache-2.0 | https://github.com/KokaKiwi/rust-hex |
| thiserror | 2.x | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror |
| tracing | 0.1.x | MIT | https://github.com/tokio-rs/tracing |
| tracing-subscriber | 0.3.x | MIT | https://github.com/tokio-rs/tracing |
| zip | 4.6.x | MIT | https://github.com/zip-rs/zip2 |
| quick-xml | 0.39.x | MIT | https://github.com/tafia/quick-xml |
| encoding_rs | 0.8.x | Apache-2.0 OR MIT | https://github.com/hsivonen/encoding_rs |
| SQLite | 3.x | Public Domain | https://sqlite.org |

> 上表为直接依赖摘要；正式发版以自动生成的传递依赖清单为准。

## 字体

- 应用不随安装包分发商业字体或开源字体文件。
- 界面使用系统字体；写作模块允许用户从本机导入 TTF / OTF，字体文件存放在用户资料库的 `fonts/` 目录，不属于安装包内容。
- 微软雅黑等商业字体只作为系统字体回退，不随包分发。

## 许可证全文

- GPL-3.0（项目自身代码）：https://www.gnu.org/licenses/gpl-3.0.html
- MIT：https://opensource.org/licenses/MIT
- Apache-2.0：https://www.apache.org/licenses/LICENSE-2.0
- BSD-2-Clause：https://opensource.org/licenses/BSD-2-Clause
- ISC：https://opensource.org/licenses/ISC
- SIL OFL 1.1：https://openfontlicense.org

## 声明

本项目自身代码采用 GPL-3.0-only；本文件列出的第三方依赖不包含 GPL / AGPL 许可的代码，不使用需付费授权的商业扩展。

如发现许可证问题，请通过项目仓库提交 issue。
