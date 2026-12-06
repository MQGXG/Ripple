# 自动滚动（P4）验证

## 范围

- 阅读页「更多 → 自动滚动」启动按像素/秒推进的自动滚动。
- 浮动控制条：暂停 / 继续、减速 / 加速、退出。
- `Esc` 退出自动滚动。
- 手动滚轮或点击阅读区自动暂停。
- TXT / Markdown 到章末自动进入下一章。
- EPUB 滚动阅读使用同一套滚动核心；翻页模式不提供自动滚动。
- PDF 可自动滚动，到末尾停止。
- 速度保存在阅读偏好中。

## 实现要点

- 新增 `useAutoScroll` composable：
  - 基准 20 px/s，速度 0.5–3.0×，步进 0.5；
  - rAF 推进，`Math.trunc` + 子像素余数补偿；
  - 单帧最大 100ms，避免后台恢复时大跳；
  - 滚动位置不再变化持续 800ms 后调用 `onReachEnd`；
  - `onReachEnd` 返回 `true` 表示续章成功，继续滚动；`false` 则停止。
- TXT 续章：`onReachEnd` 调用 `setTextChapter(next, 0)`。
- EPUB 滚动：不直接调用 `nextSection`，等待 500ms 检查滚动容器 `scrollHeight` 是否增长：
  - 增长说明连续 manager 已追加相邻章节，继续；
  - 未增长说明到书末，停止。
- 暂停交互：
  - TXT / PDF 的 `pointerdown`、`wheel` 直接暂停；
  - EPUB iframe 转发 `pointerdown` / `wheel` 事件到宿主页面暂停；
  - 控制条自身不触发暂停。
- 控制条使用语义 token，适配浅色、深色与皮肤。

## 验证

- 从 `scrollTop = 200` 启动，1.6 秒后 `232`，符合约 20 px/s。
- 暂停后 1 秒 `233 → 233`，位置不变。
- 继续 1.2 秒后 `257`，恢复推进。
- 点击加速后控制条显示 `1.5×`。
- 退出后 `268 → 268`，控制条消失。
- 章末续章：`第2章 序幕：白帝城` → `第3章 卡塞尔之门（1）`，`scrollTop 8`。
- `Esc` 可退出自动滚动。
- 截图：
  - `auto-scroll-active.png`
  - `auto-scroll-speed.png`
  - `auto-scroll-next-chapter.png`

## 边界

- EPUB 自动滚动只在滚动阅读模式可用；翻页模式暂不提供自动翻页。
- 未做分页擦除动画 / PageWipe。
- 仅支持纵向滚动。
- 速度 0.5–3.0× 为当前上限，后续可扩大。
