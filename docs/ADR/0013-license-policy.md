# ADR 0013：项目采用 MIT OR Apache-2.0 双许可

- 状态：已被取代（见 [ADR 0016](0016-license-policy-gpl.md)）
- 日期：2026-12-12
- 相关：[README.md](../../README.md)、[LICENSE](../../LICENSE)、[ADR 0005](0005-dependency-policy.md)

## 背景

项目此前没有 `LICENSE` 文件，也没有在 `package.json` / `Cargo.toml` 中声明项目自身的许可证；`THIRD_PARTY_NOTICES.md` 与 ADR 0005 只约束第三方依赖，不构成对项目代码的授权。

项目曾评估“禁止商业使用”的源码可见方案（PolyForm Noncommercial），但最终决定优先采用率、生态兼容和商业友好度，选择 OSI 认可的双许可：

- 使用者可以任选 MIT 或 Apache-2.0；
- 允许商业使用、修改、闭源分发和再分发；
- 不要求公开修改后的源码；
- 保留版权与许可声明；
- Apache-2.0 额外提供专利授权、NOTICE 与商标条款。

## 决策

1. 项目自身代码采用 **MIT OR Apache-2.0** 双许可。
2. 根目录维护：
   - `LICENSE-MIT`：MIT 全文；
   - `LICENSE-APACHE`：Apache-2.0 全文；
   - `src-tauri/LICENSE`：安装包内使用的双许可合并说明与两份全文。
3. `package.json` 与 `src-tauri/Cargo.toml` 声明 `license = "MIT OR Apache-2.0"`。
4. Tauri bundle 写入 `publisher`、`copyright`、`license` 与 `licenseFile`。
5. README 与发布文档明确双许可；第三方依赖仍按 ADR 0005 执行，禁止 GPL / AGPL 依赖。
6. 项目不再主张“禁止商业使用”；如未来需要商业限制，必须新增 ADR 并整体替换许可证体系。

## 理由

- MIT + Apache-2.0 是 Rust 生态最常见的双许可组合，降低企业采用门槛。
- MIT 简单、兼容性强；Apache-2.0 提供明确专利授权与 NOTICE 机制。
- 两种许可证都允许闭源商用，适合桌面应用被集成和分发。
- 相比 GPL / AGPL，不会把衍生作品强制开源；相比 PolyForm，不会限制商业使用。
- 采用率高，便于获得贡献、集成和社区曝光。

## 后果

- 任何人可以合法地将项目用于商业产品、修改后闭源分发或转售，只需遵守所选许可证的声明义务；项目不能再用许可证阻止直接商业使用。
- 需要维护两份许可证全文，并在安装包与 README 中保留声明。
- 接受外部贡献时，建议补 `CONTRIBUTING.md` 与 DCO，明确贡献按双许可授权。
- 依赖许可证扫描仍按 ADR 0005 执行；项目自身双许可不替代 `THIRD_PARTY_NOTICES`。
- 商标、品牌、Logo 不随代码许可证授权，仍需单独的品牌使用政策。

## 未选择方案

- **PolyForm Noncommercial 1.0.0**：可禁止商业使用，但不是 OSI 开源，采用率低，与最终“优先采用率”的目标冲突。
- **GPL / AGPL**：允许商业使用但要求衍生作品开源，不适合希望被闭源集成的桌面应用。
- **纯 MIT**：可行，但缺少 Apache-2.0 的专利授权与企业法务偏好。
- **纯 Apache-2.0**：可行，但双许可给使用者更多选择，Rust 生态更常见。
- **完全专有 / All rights reserved**：不允许二次开发与再分发，不符合项目目标。
