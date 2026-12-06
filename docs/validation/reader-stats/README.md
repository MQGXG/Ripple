# 阅读统计验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

参考阅读 / 码字类产品的统计页，验证阅读统计的完整形态：周 / 月 / 年时间范围、年度热力图、读书日历、阅读目标、阅读时段、连续天数、阅读速度、页数 / 字数、分格式与按书统计。

## 落地

- 数据：新增 migration `0004_reading_metrics.sql` 与 `0005_reading_goals.sql`。
  - `reading_sessions` 增加 `characters_read` 与 `pages_read`。
  - 新增 `reading_goals` 保存日 / 周 / 月目标秒数，0 表示未设置。
- 采集：
  - TXT / Markdown 按可见段落偏移估算已读字数。
  - PDF 按翻页数估算页数，并按当前页文本层长度估算字数。
  - EPUB 暂不估算字数，阅读速度只统计能估算的格式。
- 后端 `reading_stats_get` 扩展：
  - 最近 365 天每日数据，支持周 / 月 / 年切换与热力图；
  - `longestStreakDays`、`averagePerActiveDaySeconds`、`bestDay`、`monthSeconds`；
  - `totalCharacters`、`totalPages`、`readingSpeed`、`todayCharacters`、`todayReadingSpeed`、`totalSessions`；
  - `goals`、`hourly`（近 30 天 24 小时分布）、`formatStats`、`bookStats`。
- 统计页：
  - 周 / 月 / 年页签与上一 / 下一时间段；
  - 本期阅读、日均、单日最多；
  - 柱状图（周 / 月按天，年按月）；
  - 阅读目标：日 / 周 / 月目标分钟数、完成进度、保存目标；
  - 阅读时段：近 30 天 24 小时分布与最常阅读时段；
  - 年度活动热力图（53 周，5 档强度）；
  - 读书日历（月视图、每日分钟、本月合计）；
  - 今天、今日速度、当前连续、最长连续；
  - 全部时间：时长、速度、字数、页数、会话数、活跃天数；
  - 内容积累、分格式统计、按书籍统计、最近阅读。
- 参考码字统计平移的指标：日均、单日最多、最长连续、累计时长、累计字数 / 页数、目标进度、分格式 / 按书统计。

## 验证结果

| 检查项             | 结果                                             | 证据                                    |
| ------------------ | ------------------------------------------------ | --------------------------------------- |
| 周视图             | 11/30–12/6，共 40 分钟，日均 5 分钟，单日最多 15 分钟 | `stats-light.png`、`result.json`        |
| 月视图             | 2026 年 12 月，31 个日柱，共 40 分钟             | `stats-month.png`、`result.json`        |
| 年视图             | 2026 年，12 个月柱，共 40 分钟                   | `stats-year.png`、`result.json`         |
| 阅读目标           | 日 / 周 / 月目标保存并显示完成进度               | `stats-goals.png`、`result.json`        |
| 阅读时段           | 24 小时分布，最常在 22:00 阅读                   | `stats-goals.png`、`result.json`        |
| 年度热力图         | 53 周，近一年共 40 分钟                          | `stats-light.png`、`result.json`        |
| 读书日历           | 12 月每日分钟与本月合计                          | `stats-light-bottom.png`、`result.json` |
| 连续天数           | 当前 2 天，最长 2 天                             | `stats-light-bottom.png`                |
| 阅读速度           | 全部 600 字/分钟，今日 600 字/分钟               | `stats-light-bottom.png`、`result.json` |
| 字数 / 页数        | 24,000 字、6 页                                  | `stats-light-bottom.png`、`result.json` |
| 分格式统计         | TXT 25 分钟、PDF 15 分钟，含速度与页数           | `stats-format.png`、`result.json`       |
| 按书籍统计         | 龙族 25 分钟、format-test 15 分钟                | `stats-format.png`、`result.json`       |
| 深色模式           | `data-theme="dark"`，目标与时段图可读            | `stats-dark.png`                        |
| 皮肤模式           | `data-skin="bamboo"`，背景与卡片可读             | `stats-skin.png`                        |
| Rust 测试          | 102 passed                                       | `cargo test`                            |
| 前端测试           | 42 passed                                        | `pnpm test`                             |
| `clippy` / `fmt`   | 通过                                             | 命令输出                                |
| `typecheck` / `lint` / `build` | 通过                                | 命令输出                                |
| `check:theme`      | 通过                                             | 命令输出                                |

## 截图

- `stats-light.png`：周视图、统计卡、柱状图、阅读目标与阅读时段。
- `stats-light-bottom.png`：读书日历、连续天数、全部时间、分格式统计、内容积累与按书统计。
- `stats-goals.png`：阅读目标与阅读时段分布。
- `stats-format.png`：分格式统计、内容积累与按书统计。
- `stats-month.png`：月视图，31 个日柱。
- `stats-year.png`：年视图，12 个月柱。
- `stats-dark.png`：深色模式。
- `stats-skin.png`：竹影清风皮肤。

## 已知边界

- 阅读速度是估算值：TXT 按可见段落偏移，PDF 按页数与当前页文本长度；EPUB 暂不参与速度计算。
- 阅读时段按会话开始时间归入小时，跨小时会话不做拆分。
- 热力图、日历与分页统计保留最近 365 天每日数据；更早数据只进入累计值。
- 阅读目标只支持时长，不支持按字数 / 页数设置。
- 统计按本地日期聚合；修改系统时区后历史日期归属不会重算。
- 阅读时长在阅读器中按可见窗口累计，每 2 分钟或离开时写入；异常退出最多丢失约 2 分钟。

## 验证后清理

- 验证创建的 4 条阅读会话已删除，`reading_sessions` 为空。
- 阅读目标已重置为 0，测试 PDF 书籍已删除，资料库仍保留《龙族》。
- 阅读进度已恢复为验证前的第 2 章 offset 1132。
- 外观恢复为验证前的 `light / mountains`。
- 临时 PDF、CDP 脚本与截图在 `build/stats3-verify/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
