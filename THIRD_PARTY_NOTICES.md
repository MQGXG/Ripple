# 第三方软件声明

> 本文件是发布用的**模板**。发版前用 `license-checker` 与 `cargo-about` 生成实际清单并替换下列占位内容。
> 相关策略见 [docs/ADR/0005-dependency-policy.md](docs/ADR/0005-dependency-policy.md)。

Ripple 观澜 使用以下开源软件。各组件的版权归其作者所有，按各自许可证分发。

## 生成方式

```powershell
# 前端
pnpm dlx license-checker --summary
pnpm dlx license-checker --json > build/licenses-frontend.json

# Rust
cargo install cargo-about
cargo about generate about.hbs > build/licenses-rust.html
```

## 前端组件

| 组件 | 版本 | 许可证 | 项目地址 |
|---|---|---|---|
| Vue | 3.x | MIT | https://github.com/vuejs/core |
| Vue Router | 4.x | MIT | https://github.com/vuejs/router |
| Pinia | 3.x | MIT | https://github.com/vuejs/pinia |
| Tauri API | 2.x | MIT OR Apache-2.0 | https://github.com/tauri-apps/tauri |
| Tailwind CSS | 4.x | MIT | https://github.com/tailwindlabs/tailwindcss |
| Reka UI | 2.x | MIT | https://github.com/unovue/reka-ui |
| Lucide | 最新 | ISC | https://github.com/lucide-icons/lucide |
| TipTap | 3.x | MIT | https://github.com/ueberdosis/tiptap |
| epub.js | 0.3.x | BSD-2-Clause | https://github.com/futurepress/epub.js |
| PDF.js | 5.x | Apache-2.0 | https://github.com/mozilla/pdf.js |
| CodeMirror | 6.x | MIT | https://github.com/codemirror/dev |
| Zod | 4.x | MIT | https://github.com/colinhacks/zod |

> 上表为直接依赖摘要，发版时以自动生成清单为准。

## Rust 组件

| 组件 | 版本 | 许可证 | 项目地址 |
|---|---|---|---|
| Tauri | 2.x | MIT OR Apache-2.0 | https://github.com/tauri-apps/tauri |
| SQLx | 0.8.x | MIT OR Apache-2.0 | https://github.com/launchbadge/sqlx |
| Serde | 1.x | MIT OR Apache-2.0 | https://github.com/serde-rs/serde |
| Tokio | 1.x | MIT | https://github.com/tokio-rs/tokio |
| SQLite | 3.x | Public Domain | https://sqlite.org |

> Rust 传递依赖清单由 `cargo about` 生成，见 `build/licenses-rust.html`。

## 字体

| 字体 | 许可证 | 说明 |
|---|---|---|
| 思源宋体 / 思源黑体 | SIL OFL 1.1 | 随包分发 |
| 霞鹜文楷 | SIL OFL 1.1 | 随包分发（如使用） |
| Inter | SIL OFL 1.1 | 随包分发 |
| 微软雅黑 | 商业字体 | **不随包分发，仅作系统字体回退** |

## 许可证全文

- MIT：https://opensource.org/licenses/MIT
- Apache-2.0：https://www.apache.org/licenses/LICENSE-2.0
- BSD-2-Clause：https://opensource.org/licenses/BSD-2-Clause
- ISC：https://opensource.org/licenses/ISC
- SIL OFL 1.1：https://openfontlicense.org

## 声明

本产品不包含 GPL / AGPL 许可的代码，不使用需付费授权的商业扩展。

如发现许可证问题，请通过项目仓库提交 issue。
