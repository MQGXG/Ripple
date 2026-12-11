<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { onBeforeRouteLeave, useRoute } from 'vue-router'

import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import SaveStatus from '@/features/writer/components/SaveStatus.vue'
import WriterDeskTabs from '@/features/writer/components/WriterDeskTabs.vue'
import WriterEditor from '@/features/writer/components/WriterEditor.vue'
import WriterToolbar from '@/features/writer/components/WriterToolbar.vue'
import { useMemoAutoSave } from '@/features/writer/composables/useMemoAutoSave'
import {
  useWriterMemos,
  type MemoPageItem,
} from '@/features/writer/composables/useWriterMemos'
import type { EditorAdapter } from '@/features/writer/services/editor/editorAdapter'
import {
  exportMemoDocx,
  exportMemoEpub,
  memoExportFilename,
  prepareMemoExport,
  prepareMemoImport,
  writeMemoExport,
  type MemoExportFormat,
} from '@/features/writer/services/memoFiles'
import { createMemo, getMemo, renameMemo } from '@/features/writer/services/memos'
import { countWords, documentTextFromJson } from '@/features/writer/services/wordCount'
import { open, save } from '@/platform/dialog'
import { getCurrentWindow } from '@/platform/window'
import { toIpcError } from '@/services/ipc/invoke'
import type { MemoDetail } from '@/types/app'

const memos = useWriterMemos()
const route = useRoute()

const selected = ref<MemoDetail | null>(null)
const selectedId = ref<string | null>(null)
const baseRevision = ref(0)
const title = ref('')
const savedTitle = ref('')
const titleDirty = ref(false)
const titleSaving = ref(false)
const actionError = ref<string | null>(null)
const actionNotice = ref<string | null>(null)
const editor = ref<EditorAdapter | null>(null)
const editorKey = ref(0)
const editorTick = ref(0)
const liveWordCount = ref(0)
const titleInput = ref<HTMLInputElement | null>(null)
const dialogRoot = ref<HTMLElement | null>(null)
const exportMenu = ref<HTMLDetailsElement | null>(null)
const editorOpen = ref(false)
const changingSelection = ref(false)
const closingEditor = ref(false)

let searchTimer: ReturnType<typeof setTimeout> | null = null
let closeUnlisten: (() => void) | null = null
let allowClose = false

const autoSave = useMemoAutoSave({
  memoId: selectedId,
  baseRevision,
  getContent: () =>
    (editor.value?.getJSON() as unknown as Record<string, unknown> | undefined) ?? null,
  onSaved: (memo) => {
    // 标题可能正在独立提交；保存正文时不要用旧标题覆盖输入框。
    const currentTitle = selected.value?.title ?? memo.title
    selected.value = {
      ...memo,
      title: titleDirty.value ? currentTitle : memo.title,
    }
    liveWordCount.value = memo.wordCount
    memos.patch(memo)
  },
})

watch(memos.query, () => {
  if (searchTimer) clearTimeout(searchTimer)
  searchTimer = setTimeout(() => {
    searchTimer = null
    void memos.resetPageAndLoad()
  }, 250)
})

onMounted(async () => {
  await memos.load()

  // 全局搜索通过 ?memo=<id> 打开指定备忘录；否则预加载列表首条。
  const requestedId = readMemoQuery()
  if (requestedId) {
    await openMemo(requestedId)
  } else {
    const first = memos.memos.value[0]
    if (first) await loadMemo(first.id)
  }

  document.addEventListener('keydown', onKeydown)

  try {
    closeUnlisten = await getCurrentWindow().onCloseRequested(async (event) => {
      if (allowClose) return

      const titlePending = title.value.trim() !== savedTitle.value
      if (!autoSave.isDirty.value && !autoSave.isSaving.value && !titlePending) return

      event.preventDefault()
      await commitTitle()
      await autoSave.flush()

      const titleStillPending = title.value.trim() !== savedTitle.value
      if (!autoSave.isDirty.value && !titleStillPending) {
        allowClose = true
        await getCurrentWindow().close()
        return
      }

      // 保存失败：给用户一次明确选择，取消后回到编辑器继续处理。
      const discard = window.confirm(
        '备忘录尚未保存成功，仍要关闭吗？选择“取消”可返回继续编辑。',
      )
      if (discard) {
        allowClose = true
        await getCurrentWindow().close()
      }
    })
  } catch {
    // 浏览器模式下没有 Tauri 窗口；忽略。
  }
})

onBeforeUnmount(() => {
  if (searchTimer) clearTimeout(searchTimer)
  document.removeEventListener('keydown', onKeydown)
  closeUnlisten?.()
  autoSave.dispose()
})

onBeforeRouteLeave(async () => {
  if (!editorOpen.value) return true

  const saved = await ensureSaved()
  if (!saved) return false
  if (autoSave.isDirty.value || title.value.trim() !== savedTitle.value) {
    return window.confirm('备忘录尚未保存，仍要离开吗？')
  }
  return true
})

function readMemoQuery(): string | null {
  const value = route.query.memo
  return typeof value === 'string' && value.trim() ? value : null
}

function onKeydown(event: KeyboardEvent) {
  if (event.key !== 'Escape' || !editorOpen.value) return
  if (event.defaultPrevented || event.isComposing) return
  // 链接弹窗、表格选择器等内部浮层先消费 Esc，避免同时关闭备忘录。
  if (
    document.querySelector('[data-writer-link-dialog]') ||
    document.querySelector('[data-writer-table-picker]')
  ) {
    return
  }
  event.preventDefault()
  void closeEditor()
}

async function loadMemo(id: string): Promise<boolean> {
  actionError.value = null
  autoSave.resetForDocument()

  try {
    const memo = await getMemo(id)
    selected.value = memo
    selectedId.value = memo.id
    title.value = memo.title
    savedTitle.value = memo.title
    titleDirty.value = false
    baseRevision.value = memo.revision
    liveWordCount.value = memo.wordCount
    editor.value = null
    editorKey.value += 1
    return true
  } catch (cause) {
    actionError.value = toIpcError(cause).message
    return false
  }
}

function clearSelection() {
  autoSave.resetForDocument()
  editorOpen.value = false
  selected.value = null
  selectedId.value = null
  baseRevision.value = 0
  title.value = ''
  savedTitle.value = ''
  titleDirty.value = false
  editor.value = null
  editorKey.value += 1
  liveWordCount.value = 0
}

async function openMemo(id: string) {
  if (changingSelection.value) return

  changingSelection.value = true
  try {
    if (!(await loadMemo(id))) return
    editorOpen.value = true
    await nextTick()
    dialogRoot.value?.focus()
  } finally {
    changingSelection.value = false
  }
}

/**
 * 切换 / 关闭前先落盘。保存失败时让用户明确选择：继续会丢失未保存内容，取消则留在当前条目。
 */
async function ensureSaved(): Promise<boolean> {
  if (!(await commitTitle())) return false
  if (!autoSave.isDirty.value && !autoSave.isSaving.value) return true

  await autoSave.flush()
  if (!autoSave.isDirty.value) return true

  return window.confirm('当前备忘录尚未保存成功，继续操作会丢失未保存的修改。仍要继续吗？')
}

async function commitTitle(): Promise<boolean> {
  const memo = selected.value
  if (!memo || titleSaving.value) return true

  const next = title.value.trim() || '无标题备忘录'
  if (next === savedTitle.value) {
    titleDirty.value = false
    return true
  }

  titleSaving.value = true
  actionError.value = null

  try {
    const renamed = await renameMemo(memo.id, next)
    if (selectedId.value !== renamed.id) return true

    selected.value = { ...(selected.value ?? renamed), ...renamed }
    title.value = renamed.title
    savedTitle.value = renamed.title
    titleDirty.value = false
    memos.patch(renamed)
    return true
  } catch (cause) {
    actionError.value = toIpcError(cause).message
    return false
  } finally {
    titleSaving.value = false
  }
}

function onTitleInput() {
  titleDirty.value = title.value.trim() !== savedTitle.value
}

async function closeEditor() {
  if (closingEditor.value || !editorOpen.value) return

  closingEditor.value = true
  try {
    if (!(await commitTitle())) return
    await autoSave.flush()

    if (autoSave.isDirty.value || title.value.trim() !== savedTitle.value) {
      if (!window.confirm('备忘录尚未保存成功，仍要关闭吗？')) return
    }

    clearSelection()
  } finally {
    closingEditor.value = false
  }
}

async function createDraft() {
  if (changingSelection.value) return

  changingSelection.value = true
  actionError.value = null

  try {
    if (!(await ensureSaved())) return
    // 新建条目应出现在第一页；先回到活动列表并清空过滤，避免刚创建就被隐藏。
    if (memos.status.value !== 'active') await memos.setStatus('active')
    if (memos.query.value) {
      memos.query.value = ''
    }
    const memo = await createMemo()
    await memos.resetPageAndLoad()
    if (!(await loadMemo(memo.id))) return
    editorOpen.value = true
    await nextTick()
    titleInput.value?.focus()
    titleInput.value?.select()
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  } finally {
    changingSelection.value = false
  }
}

/** 从 md / txt / docx 文件新建一条备忘录，标题取自文件名或文档元数据。 */
async function importMemoFile() {
  if (changingSelection.value) return

  const path = await open({
    multiple: false,
    filters: [{ name: 'Markdown / 文本 / Word', extensions: ['md', 'markdown', 'txt', 'docx'] }],
  })

  if (!path || Array.isArray(path)) return

  changingSelection.value = true
  actionError.value = null

  try {
    if (!(await ensureSaved())) return

    const prepared = await prepareMemoImport(path)

    if (prepared.warnings.length > 0) {
      const details = prepared.warnings.slice(0, 10).join('\n')
      const more =
        prepared.warnings.length > 10 ? `\n…共 ${prepared.warnings.length} 条提示` : ''
      if (!window.confirm(`以下内容可能无法完整导入：\n\n${details}${more}\n\n继续导入？`)) {
        return
      }
    }

    if (memos.status.value !== 'active') await memos.setStatus('active')
    if (memos.query.value) memos.query.value = ''

    const memo = await createMemo({
      title: prepared.title,
      contentJson: prepared.contentJson,
    })
    await memos.resetPageAndLoad()
    if (!(await loadMemo(memo.id))) return

    editorOpen.value = true
    await nextTick()
    dialogRoot.value?.focus()
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  } finally {
    changingSelection.value = false
  }
}

async function showTrash() {
  await memos.setStatus('deleted')
}

async function showActive() {
  await memos.setStatus('active')
}

async function moveSelectedToTrash() {
  const memo = selected.value
  if (!memo) return
  if (!(await ensureSaved())) return

  try {
    await memos.remove(memo.id)
    clearSelection()
  } catch {
    // 错误已由 useWriterMemos 写入列表级 error。
  }
}

async function restoreMemoItem(id: string) {
  actionError.value = null

  try {
    await memos.restore(id)
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
}

async function purgeMemoItem(id: string) {
  if (!window.confirm('彻底删除后无法恢复，确定删除这条备忘录吗？')) return

  actionError.value = null

  try {
    await memos.purge(id)
    if (selectedId.value === id) clearSelection()
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
}

function onEditorReady(adapter: EditorAdapter) {
  editor.value = adapter
  editorTick.value += 1
  liveWordCount.value = selected.value?.wordCount ?? 0
}

function onEditorUpdate() {
  autoSave.markDirty()
  editorTick.value += 1
  if (editor.value) {
    liveWordCount.value = countWords(documentTextFromJson(editor.value.getJSON()))
  }
}

function onEditorSelectionChange() {
  editorTick.value += 1
}

/** 导出当前备忘录：Markdown 保留格式，TXT 为纯文本，DOCX 交给 Rust 渲染。 */
async function exportMemo(format: MemoExportFormat) {
  const memo = selected.value
  if (!memo) return

  if (exportMenu.value) exportMenu.value.open = false
  actionError.value = null
  actionNotice.value = null

  if (!(await commitTitle())) return
  await autoSave.flush()

  if (autoSave.isDirty.value) {
    actionError.value = '正文尚未保存成功，已取消导出。'
    return
  }

  try {
    if (format === 'docx' || format === 'epub') {
      const path = await save({
        defaultPath: memoExportFilename(title.value.trim() || savedTitle.value, format),
        filters:
          format === 'docx'
            ? [{ name: 'Word 文档', extensions: ['docx'] }]
            : [{ name: 'EPUB 电子书', extensions: ['epub'] }],
      })

      if (!path) return

      const result =
        format === 'docx'
          ? await exportMemoDocx(memo.id, path)
          : await exportMemoEpub(memo.id, path)
      actionNotice.value =
        result.warnings.length > 0
          ? `已导出到 ${result.path}；${result.warnings.length} 处格式可能丢失`
          : `已导出到 ${result.path}`
      return
    }

    const prepared = await prepareMemoExport(memo.id, format)

    if (prepared.warnings.length > 0) {
      const details = prepared.warnings.slice(0, 10).join('\n')
      const more =
        prepared.warnings.length > 10 ? `\n…共 ${prepared.warnings.length} 条提示` : ''
      if (!window.confirm(`导出前请注意：\n\n${details}${more}\n\n继续导出？`)) return
    }

    const path = await save({
      defaultPath: memoExportFilename(title.value.trim() || savedTitle.value, format),
      filters:
        format === 'md'
          ? [{ name: 'Markdown', extensions: ['md'] }]
          : [{ name: '文本文件', extensions: ['txt'] }],
    })

    if (!path) return

    await writeMemoExport(path, format, prepared.content)
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
}

async function reloadSelected() {
  const id = selectedId.value
  if (!id) return
  await loadMemo(id)
}

async function copyToNewMemo() {
  const content =
    (editor.value?.getJSON() as unknown as Record<string, unknown> | undefined) ??
    selected.value?.contentJson

  if (!content) return

  actionError.value = null

  try {
    const copy = await createMemo({
      title: `${title.value.trim() || '无标题备忘录'}（副本）`,
      contentJson: content,
    })
    await memos.resetPageAndLoad()
    await loadMemo(copy.id)
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
}

function goPage(item: MemoPageItem) {
  if (typeof item === 'number') void memos.setPage(item)
}

function formatUpdatedAt(value: string): string {
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return ''
  return date.toLocaleString('zh-CN', {
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
  })
}
</script>

<template>
  <section class="flex h-full flex-col bg-canvas">
    <header class="flex flex-wrap items-center gap-x-6 gap-y-3 px-8 pb-4 pt-6">
      <WriterDeskTabs active="memos" />

      <div class="ml-auto flex items-center gap-3">
        <span class="flex items-center gap-1.5 text-xs text-ink/40" title="V1 数据只保存在本机">
          <span class="h-1.5 w-1.5 rounded-full bg-accent/60" />
          本地保存
        </span>
        <button
          type="button"
          class="rounded border border-line bg-surface px-3 py-1.5 text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          title="从 Markdown、TXT 或 Word 新建备忘录"
          @click="importMemoFile"
        >
          导入
        </button>
        <button
          type="button"
          class="rounded border border-line bg-surface px-3 py-1.5 text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="createDraft"
        >
          ＋ 新建备忘录
        </button>
      </div>
    </header>

    <div
      class="flex flex-wrap items-center gap-3 border-y border-line px-8 py-2.5"
    >
      <input
        v-model="memos.query.value"
        type="search"
        class="h-8 w-64 rounded border border-line bg-surface px-2 text-xs text-ink outline-none placeholder:text-ink/30"
        placeholder="搜索标题或正文"
        aria-label="搜索备忘录"
      />

      <div class="flex items-center gap-1">
        <button
          type="button"
          class="rounded px-2 py-1 text-xs transition"
          :class="
            memos.status.value === 'active'
              ? 'bg-surface-muted text-ink'
              : 'text-ink/45 hover:bg-surface-muted hover:text-ink'
          "
          @click="showActive"
        >
          全部
        </button>
        <button
          type="button"
          class="rounded px-2 py-1 text-xs transition"
          :class="
            memos.status.value === 'deleted'
              ? 'bg-surface-muted text-ink'
              : 'text-ink/45 hover:bg-surface-muted hover:text-ink'
          "
          @click="showTrash"
        >
          回收站
        </button>
      </div>

      <span class="text-[11px] text-ink/30">共 {{ memos.total.value }} 条</span>
    </div>

    <div class="min-h-0 flex-1 overflow-y-auto px-8 py-6">
      <div v-if="memos.error.value" class="mb-4">
        <ErrorBanner :message="memos.error.value.message" />
      </div>
      <div v-if="actionError" class="mb-4">
        <ErrorBanner :message="actionError" />
      </div>

      <p
        v-if="!memos.loading.value && memos.memos.value.length === 0"
        class="py-24 text-center text-sm leading-6 text-ink/35"
      >
        {{
          memos.query.value.trim()
            ? '没有匹配的备忘录'
            : memos.status.value === 'deleted'
              ? '回收站是空的'
              : '还没有备忘录，点右上角新建一条'
        }}
      </p>

      <div
        v-else
        class="columns-1 gap-4 sm:columns-2 xl:columns-3 2xl:columns-4"
      >
        <article
          v-for="memo in memos.memos.value"
          :key="memo.id"
          class="mb-4 break-inside-avoid rounded-lg border border-line bg-surface p-4 shadow-sm transition"
          :class="
            memos.status.value === 'active'
              ? 'cursor-pointer hover:-translate-y-0.5 hover:border-accent/40 hover:shadow-md'
              : ''
          "
          :tabindex="memos.status.value === 'active' ? 0 : undefined"
          :role="memos.status.value === 'active' ? 'button' : undefined"
          @click="memos.status.value === 'active' && openMemo(memo.id)"
          @keydown.enter.prevent="
            memos.status.value === 'active' && openMemo(memo.id)
          "
        >
          <h3 class="line-clamp-2 text-sm font-semibold leading-5 text-ink">
            {{ memo.title || '无标题备忘录' }}
          </h3>
          <p
            class="mt-2 line-clamp-5 whitespace-pre-wrap break-words text-xs leading-5 text-ink/55"
          >
            {{ memo.preview || '空白备忘录' }}
          </p>

          <div
            class="mt-3 flex items-center justify-between gap-2 text-[10px] text-ink/30"
          >
            <span>{{ formatUpdatedAt(memo.updatedAt) }}</span>
            <span>{{ memo.wordCount }} 字</span>
          </div>

          <div
            v-if="memos.status.value === 'deleted'"
            class="mt-2 flex items-center gap-2 border-t border-line pt-2 text-[11px]"
          >
            <button
              type="button"
              class="rounded px-1.5 py-0.5 text-accent hover:bg-surface-muted"
              @click.stop="restoreMemoItem(memo.id)"
            >
              恢复
            </button>
            <button
              type="button"
              class="rounded px-1.5 py-0.5 text-danger hover:bg-danger-soft"
              @click.stop="purgeMemoItem(memo.id)"
            >
              彻底删除
            </button>
          </div>
        </article>
      </div>
    </div>

    <footer
      v-if="memos.totalPages.value > 1"
      class="flex flex-wrap items-center justify-center gap-1.5 border-t border-line px-8 py-3 text-xs"
    >
      <button
        type="button"
        class="rounded px-2 py-1 text-ink/55 transition hover:bg-surface-muted hover:text-ink disabled:cursor-not-allowed disabled:text-ink/20 disabled:hover:bg-transparent"
        :disabled="!memos.hasPrev.value"
        @click="memos.setPage(memos.page.value - 1)"
      >
        上一页
      </button>

      <template v-for="(item, index) in memos.pageItems.value" :key="index">
        <span v-if="item === 'ellipsis'" class="px-1 text-ink/30">…</span>
        <button
          v-else
          type="button"
          class="min-w-7 rounded px-2 py-1 transition"
          :class="
            item === memos.page.value
              ? 'bg-accent text-on-accent'
              : 'text-ink/55 hover:bg-surface-muted hover:text-ink'
          "
          @click="goPage(item)"
        >
          {{ item }}
        </button>
      </template>

      <button
        type="button"
        class="rounded px-2 py-1 text-ink/55 transition hover:bg-surface-muted hover:text-ink disabled:cursor-not-allowed disabled:text-ink/20 disabled:hover:bg-transparent"
        :disabled="!memos.hasNext.value"
        @click="memos.setPage(memos.page.value + 1)"
      >
        下一页
      </button>
    </footer>

    <div
      v-if="editorOpen && selected"
      class="fixed inset-0 z-50 flex items-center justify-center bg-canvas/70 px-6 py-8 backdrop-blur-sm"
      @click.self="closeEditor"
    >
      <section
        ref="dialogRoot"
        class="flex h-[85vh] w-full max-w-5xl flex-col overflow-hidden rounded-lg border border-line bg-surface shadow-xl outline-none"
        role="dialog"
        aria-modal="true"
        aria-label="编辑备忘录"
        tabindex="-1"
      >
        <header class="flex flex-wrap items-center gap-3 border-b border-line px-6 py-3">
          <input
            ref="titleInput"
            v-model="title"
            type="text"
            class="min-w-40 flex-1 bg-transparent text-lg font-semibold text-ink outline-none placeholder:text-ink/30"
            placeholder="无标题备忘录"
            @input="onTitleInput"
            @keydown.enter.prevent="commitTitle"
            @blur="commitTitle"
          />

          <span class="text-[11px] text-ink/35">{{ liveWordCount }} 字</span>

          <details ref="exportMenu" class="relative">
            <summary
              class="list-none cursor-pointer rounded px-2 py-1 text-xs text-ink/50 transition hover:bg-surface-muted hover:text-ink"
              title="导出当前备忘录"
            >
              导出
            </summary>
            <div
              class="absolute right-0 z-20 mt-1 w-36 overflow-hidden rounded-md border border-line bg-surface py-1 shadow-lg"
            >
              <button
                type="button"
                class="block w-full px-3 py-1.5 text-left text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
                @click="exportMemo('md')"
              >
                导出 Markdown
              </button>
              <button
                type="button"
                class="block w-full px-3 py-1.5 text-left text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
                @click="exportMemo('txt')"
              >
                导出纯文本
              </button>
              <button
                type="button"
                class="block w-full px-3 py-1.5 text-left text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
                @click="exportMemo('docx')"
              >
                导出 Word (.docx)
              </button>
              <button
                type="button"
                class="block w-full px-3 py-1.5 text-left text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
                @click="exportMemo('epub')"
              >
                导出 EPUB (.epub)
              </button>
            </div>
          </details>

          <SaveStatus
            :status="autoSave.status.value"
            :label="autoSave.statusLabel.value"
            :error-message="autoSave.saveError.value?.message"
            :conflict-revision="autoSave.conflictRevision.value"
            copy-label="复制为新备忘录"
            @retry="autoSave.retry"
            @reload="reloadSelected"
            @copy="copyToNewMemo"
          />

          <button
            type="button"
            class="rounded px-2 py-1 text-xs text-ink/50 transition hover:bg-surface-muted hover:text-danger"
            @click="moveSelectedToTrash"
          >
            删除
          </button>
          <button
            type="button"
            class="rounded px-1.5 text-xl leading-none text-ink/40 transition hover:bg-surface-muted hover:text-ink"
            title="关闭"
            aria-label="关闭"
            @click="closeEditor"
          >
            ×
          </button>
        </header>

        <WriterToolbar
          :editor="editor"
          :tick="editorTick"
          :enable-images="false"
        />

        <div v-if="actionError" class="px-6 pt-3">
          <ErrorBanner :message="actionError" />
        </div>

        <p
          v-if="actionNotice"
          class="mx-6 mt-3 rounded border border-line bg-surface px-3 py-2 text-xs text-ink/60"
        >
          {{ actionNotice }}
        </p>

        <WriterEditor
          :key="editorKey"
          :content="selected.contentJson"
          @ready="onEditorReady"
          @update="onEditorUpdate"
          @selection-change="onEditorSelectionChange"
        />
      </section>
    </div>
  </section>
</template>
