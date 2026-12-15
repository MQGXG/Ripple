# ADR 0005：依赖引入与许可证策略

- 状态：已接受
- 日期：2026-12-04
- 相关：[DEPENDENCIES.md](../DEPENDENCIES.md)、[SECURITY.md](../SECURITY.md)

## 背景

项目全部使用开源依赖，需要明确：什么能引入、什么禁止、如何保证商用合规、如何控制可维护性。

## 决策

### 1. 许可证红线

| 类别 | 规则 |
|---|---|
| 允许 | MIT、Apache-2.0、BSD、ISC、SIL OFL 1.1、Public Domain、Unlicense |
| 禁止 | GPL、AGPL、SSPL、来源不明或自定义限制性许可 |
| 默认不用 | 商业授权、订阅制、免费额度有限制 |

所有直接依赖与传递依赖都必须满足上述规则。本红线只约束第三方依赖；项目自身代码许可证见 [ADR 0016](0016-license-policy-gpl.md)（GPL-3.0-only），第三方依赖继续使用宽松许可以保留未来调整空间。

### 2. 付费扩展边界

- 不使用 TipTap Pro 扩展（Collaboration、Comments、Version History、AI、Conversion）。
- 不使用 Tailwind Plus 组件库。
- 不引入任何「免费试用 / 商业授权」的库作为核心能力。

### 3. 字体

- 只打包 SIL OFL 1.1 字体或使用系统字体。
- 不打包微软雅黑等商业字体。
- 字体文件与许可证一并归档。

### 4. 版本策略

- 前端：`^` 锁主版本，提交 lockfile。
- Rust：常规 crate 用 `^` 主版本；0.x 用 `=` 精确锁。
- 每季度集中升级一次，单独任务，跑全量测试。
- 大版本升级必须写 ADR 或更新本文件。

### 5. 可维护性

- 高风险库必须包在适配层后面：
  - `ReaderAdapter` 隔离 epub.js / PDF.js
  - `EditorAdapter` 隔离 TipTap
  - `SearchAdapter` 隔离 FTS5 分词
  - `BackupTarget` 隔离本地目录与未来对象存储
  - `StorageProvider` 隔离本地文件与未来云端
- 页面与业务 service 不直接依赖第三方库 API。

### 6. 合规动作

- 前端：`pnpm dlx license-checker --summary`
- Rust：`cargo about generate about.hbs`
- 产出 `THIRD_PARTY_NOTICES.txt`，随安装包或 About 页提供。
- CI 检查传递依赖，发现禁用许可证报警。

## 理由

- 商用合规是发布前提，不能等发版前才补。
- 付费扩展会形成长期成本与升级绑定。
- 适配层把「换库」从重写功能降级为换实现。
- 精确锁 0.x 版本避免意外 breaking change。

## 代价

- 适配层增加少量样板代码。
- 季度升级需要额外测试时间。
- 许可证扫描增加 CI 步骤。

## 影响

- 新增依赖必须更新 [DEPENDENCIES.md](../DEPENDENCIES.md)。
- 发布流程包含许可证清单生成。
- 代码审查检查是否直接依赖了应被适配层隔离的库。
