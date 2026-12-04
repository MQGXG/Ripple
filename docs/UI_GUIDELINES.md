# 界面规范与设计 Token

> 状态：V1.0
> 读者：前端、设计
> 上游：[BRAND.md](BRAND.md)、[FRONTEND.md](FRONTEND.md)
> 下游：无

## 1. 设计风格

**Editorial Design（编辑式设计）+ Minimal Desktop UI（极简桌面界面）。**

参考方向：现代编辑部、数字图书馆、专业写作工作室，而不是传统办公软件。

目标：

- 清晰的信息层级。
- 舒适的长时间阅读体验。
- 稳定、易理解的导航。
- 低干扰的写作环境。
- 阅读、笔记与写作之间自然衔接。

## 2. 整体布局

1. **顶部工具栏**：品牌标识、全局搜索、当前工作区、窗口控制。
2. **左侧导航**：稳定的功能入口。
3. **主内容区**：书库、阅读器、笔记或编辑器。
4. **辅助面板**：目录、批注、笔记、属性，按需显示。

左侧导航：观澜（总览）/ 书库 / 最近阅读 / 高亮 / 摘录 / 笔记 / 文档 / 设置。

底部：标签管理、搜索、设置、本地资料库状态。

阅读器与编辑器沿用同一套全局导航，避免页面切换时产品体验断裂。

## 3. 组件规范

| 组件 | 规范 |
|---|---|
| 按钮 | 低圆角，避免胶囊式按钮泛滥 |
| 卡片 | 浅色底、微弱边界 |
| 弹窗 | 简洁、明确层级 |
| 输入框 | 柔和边框，聚焦时使用墨色描边 |
| 侧边栏 | 固定宽度、低对比度背景 |
| 分割线 | 细线、浅灰 |
| 图标 | 统一线性图标，必要时使用填充 |
| 正文 | 中文优先系统字体，英文使用现代无衬线字体 |

品牌展示字体不直接用于正文编辑区域。正文优先保证阅读舒适度和系统兼容性。

## 4. 动效

- 页面切换：短暂淡入。
- 侧边栏：轻微滑动。
- 弹窗：淡入与轻微缩放。
- 阅读进度：平滑变化。
- 保存状态：轻量提示，不使用大型成功弹窗。

动效帮助用户理解状态，而不是持续吸引注意力。

## 5. Design Token

```css
:root {
  /* Brand */
  --ripple-ivory: #F7F4EC;
  --ripple-ink: #1F2328;
  --ripple-teal: #4A6572;
  --ripple-mist: #E6E2D8;
  --ripple-stone: #D2CEC5;

  /* Surface */
  --surface-app: #F7F4EC;
  --surface-panel: #FFFFFF;
  --surface-sidebar: #F0EDE4;
  --surface-hover: #E6E2D8;

  /* Text */
  --text-primary: #1F2328;
  --text-secondary: #5F666D;
  --text-tertiary: #8A9199;
  --text-inverse: #F7F4EC;

  /* Border */
  --border-subtle: #E6E2D8;
  --border-default: #D2CEC5;

  /* State */
  --state-focus: #4A6572;
  --state-success: #4F7A5C;
  --state-warning: #9A7B3F;
  --state-error: #9B4A44;

  /* Shape */
  --radius-small: 5px;
  --radius-medium: 9px;
  --radius-large: 14px;

  /* Elevation */
  --shadow-card: 0 2px 10px rgba(31, 35, 40, .04);
  --shadow-dialog: 0 12px 40px rgba(31, 35, 40, .12);
}
```

### 深色模式

```css
:root[data-theme="dark"] {
  --surface-app: #171A1D;
  --surface-panel: #1F2328;
  --surface-sidebar: #1B1F23;
  --surface-hover: #262B30;

  --text-primary: #E8E4DA;
  --text-secondary: #A9AFB5;
  --text-tertiary: #6F767D;
  --text-inverse: #171A1D;

  --border-subtle: #2A2F34;
  --border-default: #3A4046;

  --ripple-teal: #7FA3B0;
  --state-focus: #7FA3B0;

  --shadow-card: 0 2px 10px rgba(0, 0, 0, .28);
  --shadow-dialog: 0 12px 40px rgba(0, 0, 0, .48);
}
```

### Tailwind 映射

Tailwind v4 使用 `@theme`：

```css
@import "tailwindcss";

@theme {
  --color-ivory: #F7F4EC;
  --color-ink: #1F2328;
  --color-teal: #4A6572;
  --color-mist: #E6E2D8;
  --color-stone: #D2CEC5;
  --radius-sm: 5px;
  --radius-md: 9px;
  --radius-lg: 14px;
}
```

组件统一引用 token，不在页面写死色值。

## 6. 可访问性

- 正文对比度不低于 4.5:1；大字号不低于 3:1。
- 焦点态必须可见，使用 `--state-focus`。
- 不只用颜色传达状态，配合图标或文字。
- 键盘可达：所有主要操作有快捷键或 Tab 路径。

## 7. 缩放与像素

- 支持 100%、125%、150%、175% 系统缩放。
- 1 物理像素分割线需按 DPR 计算。
- 在真实 Windows 窗口尺寸与缩放下检查，不只看设计稿。
