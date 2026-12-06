# 书库分组、视图与封面验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-07
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 范围

- 网格 / 列表视图切换，并记住选择。
- 自定义分组：全部 / 未分组 / 分组标签、新建、重命名、删除、移动书籍。
- 书库搜索、排序。
- 网格加号与顶部「导入书籍」入口。
- 通过系统拖拽把 EPUB / PDF / TXT / Markdown 直接拖入书库。
- 点击书籍打开详情浮层，不再强制跳转详情路由。
- 书籍封面：选择、更换、移除本地图片；书库卡片、详情浮层与首页同步显示。

## 实现

### 数据

- 新增 migration `0009_book_groups.sql`：
  - `book_groups(id, name, sort_order, created_at, updated_at)`
  - `books.group_id`，未分组为 `NULL`
  - 删除分组时先把书籍 `group_id` 置空，再删除分组。
- `books_list` 返回书库卡片需要的字段：
  - `coverPath`
  - `groupId`
  - `createdAt`
  - `progressPercent`
  - `lastReadAt`
  - `fileSize`

### 后端

- `BookGroupService`：创建、重命名、删除、移动书籍。
- `BookCoverService`：校验 PNG / JPG / WebP（≤ 10 MB），复制到 `library/covers/`，替换时清理旧文件。
- 命令：
  - `book_groups_list`
  - `book_groups_create`
  - `book_groups_rename`
  - `book_groups_delete`
  - `books_assign_group`
  - `books_set_cover`
  - `books_clear_cover`

### 前端

- `LibraryPage`：
  - 搜索书名 / 作者。
  - 最近更新 / 最早更新 / 最新创建 / 书名 / 文件大小排序。
  - 网格 / 列表切换，写入 `ripple.library.view`。
  - 分组标签与计数。
  - 卡片菜单：阅读、详情、移动到分组、删除。
  - 顶部与网格加号导入入口。
- `BookDetailOverlay`：封面、作者、分组、格式、文件大小、进度、最近阅读、简介、继续阅读、编辑详情、删除。
- `BookGroupsDialog`：新建、重命名、删除分组。
- `useBookImport`：支持一次导入多个路径；拖拽导入与顶部导入共用。
- `getCurrentWebview().onDragDropEvent`：
  - `enter/over` 显示虚线拖放遮罩。
  - `drop` 过滤 EPUB / PDF / TXT / MD 后逐个导入。
- `BookCover` 支持真实封面；没有封面时使用标题占位。
- `BookDetailPage` 与 `BookDetailOverlay` 提供「选择封面 / 更换封面 / 移除封面」。
- 首页「继续阅读」与书架卡片带上 `coverPath`，与书库共用封面。

## 验证结果

| 检查项 | 结果 | 证据 |
|---|---|---|
| 网格视图 | 封面卡片、作者、分组、进度正常 | `library-grid.png` |
| 列表视图 | 缩略封面、标题、作者、分组、进度、时间 | `library-list.png` |
| 分组创建 | 创建「我的书架」后标签计数为 0 | 运行记录 |
| 移动分组 | 龙族从「未分组」移到「我的书架」，计数 `1 / 0` | `library-grid.png` |
| 分组重命名 | 「我的书架」改名为「测试分组」成功 | 运行记录 |
| 分组删除 | 删除后书籍回到未分组，分组列表清空 | 运行记录 |
| 详情浮层 | 点击卡片打开，显示分组、大小、进度、简介 | `library-detail.png` |
| 浅色主题 | 卡片、分组栏、封面在浅色皮肤下正常 | `library-light.png` |
| 分组管理 | 空状态、新建输入、关闭按钮正常 | `library-groups.png` |
| 真实封面 | 设置封面后网格卡片显示图片 | `library-cover.png` |
| 详情浮层封面 | 封面、更换 / 移除按钮显示正常 | `library-cover-detail.png` |
| 深色主题 | 卡片、背景、文字均为深色语义 token | 运行记录 |
| 前端测试 | 52 passed | `pnpm test` |
| Rust 测试 | 119 passed | `cargo test` |
| `pnpm build` / `check:theme` | 通过 | 命令输出 |

## 已知边界

- 拖拽导入已接入 Tauri 原生拖放事件，但自动化验证未模拟真实系统拖拽；导入命令本身由现有测试覆盖。
- 分组目前是一本书归属一个分组；不支持同一本书出现在多个分组。
- 分组排序按创建顺序，暂未提供拖拽排序。
- 书库列表受 `books_list` 500 本上限约束。
- 详情浮层为只读展示；编辑元数据仍进入独立详情页。
- 删除书籍仍使用系统确认框。

## 验证后清理

- 测试分组「我的书架 / 测试分组」已删除，龙族回到未分组。
- 侧栏恢复为隐藏，外观恢复为浅色 + `mountains` 皮肤。
- 临时截图与 CDP 脚本在 `build/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
