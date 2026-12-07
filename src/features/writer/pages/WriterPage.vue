<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { onBeforeRouteLeave } from 'vue-router'

import EmptyState from '@/components/ui/EmptyState.vue'
import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import { buttonVariants } from '@/components/ui/buttonStyles'
import SaveStatus from '@/features/writer/components/SaveStatus.vue'
import VersionHistoryPanel from '@/features/writer/components/VersionHistoryPanel.vue'
import WriterEditor from '@/features/writer/components/WriterEditor.vue'
import WriterSidebar from '@/features/writer/components/WriterSidebar.vue'
import WriterToolbar from '@/features/writer/components/WriterToolbar.vue'
import { useWriterAutoSave } from '@/features/writer/composables/useWriterAutoSave'
import { useWriterWorkspace } from '@/features/writer/composables/useWriterWorkspace'
import { uploadDocumentAsset } from '@/features/writer/services/documentAssets'
import { createDocument } from '@/features/writer/services/documents'
import { exportMarkdownFile, readMarkdownFile } from '@/features/writer/services/documentMarkdown'
import {
  createDocumentVersion,
  listDocumentVersions,
  restoreDocumentVersion,
} from '@/features/writer/services/documentVersions'
import type { EditorAdapter } from '@/features/writer/services/editor/editorAdapter'
import {
  parseMarkdownToDocument,
  serializeDocumentToMarkdown,
} from '@/features/writer/services/editor/markdownConversion'
import { open, save } from '@/platform/dialog'
import { getCurrentWindow } from '@/platform/window'
import { toIpcError } from '@/services/ipc/invoke'
import type { DocumentVersionSummary } from '@/types/app'

const workspace = useWriterWorkspace()
const editor = ref<EditorAdapter | null>(null)
const toolbarTick = ref(0)
const editorKey = ref(0)
const title = ref('')
const savedTitle = ref('')
const titleDocumentId = ref<string | null>(null)
const baseRevision = ref(0)
const versionOpen = ref(false)
const versions = ref<DocumentVersionSummary[]>([])
const versionsLoading = ref(false)
const actionError = ref<string | null>(null)
let closeUnlisten: (() => void) | null = null
let allowClose = false

const documentId = computed(() => workspace.activeDocument.value?.id ?? null)

const autoSave = useWriterAutoSave({
  documentId,
  baseRevision,
  getContent: () =>
    (editor.value?.getJSON() as unknown as Record<string, unknown> | undefined) ?? null,
  onSaved: (document) => {
    workspace.applySavedDocument(document)
    baseRevision.value = document.revision
    savedTitle.value = document.title
  },
})

watch(
  () => workspace.activeDocument.value?.id,
  () => {
    syncActiveDocument()
  },
  { immediate: true },
)

onMounted(async () => {
  await workspace.refresh()

  try {
    closeUnlisten = await getCurrentWindow().onCloseRequested(async (event) => {
      if (allowClose || !autoSave.isDirty.value) return

      event.preventDefault()
      await autoSave.flush()

      if (!autoSave.isDirty.value) {
        allowClose = true
        await getCurrentWindow().close()
      }
    })
  } catch {
    // 浏览器模式下没有 Tauri 窗口；忽略。
  }
})

onBeforeUnmount(() => {
  autoSave.dispose()
  closeUnlisten?.()
})

onBeforeRouteLeave(async () => {
  await autoSave.flush()
  if (!autoSave.isDirty.value) return true
  return window.confirm('文档尚未保存，仍要离开吗？')
})

function syncActiveDocument() {
  const document = workspace.activeDocument.value
  autoSave.resetForDocument()
  actionError.value = null

  if (!document) {
    title.value = ''
    savedTitle.value = ''
    titleDocumentId.value = null
    baseRevision.value = 0
    editor.value = null
    editorKey.value += 1
    versions.value = []
    return
  }

  title.value = document.title
  savedTitle.value = document.title
  titleDocumentId.value = document.id
  baseRevision.value = document.revision
  editorKey.value += 1
  versions.value = []

  if (versionOpen.value) {
    void loadVersions()
  }
}

function onEditorReady(adapter: EditorAdapter) {
  editor.value = adapter
}

function onEditorUpdate() {
  autoSave.markDirty()
}

async function commitTitle() {
  const document = workspace.activeDocument.value
  if (!document || titleDocumentId.value !== document.id) return

  const next = title.value.trim()
  if (!next) {
    title.value = savedTitle.value
    return
  }

  if (next === savedTitle.value) return

  await workspace.renameActiveDocument(next)
  savedTitle.value = next
  title.value = next
}

async function insertImage() {
  const document = workspace.activeDocument.value
  if (!document || !editor.value) return

  const path = await open({
    multiple: false,
    filters: [{ name: '图片', extensions: ['png', 'jpg', 'jpeg', 'webp', 'gif'] }],
  })

  if (!path || Array.isArray(path)) return

  try {
    const asset = await uploadDocumentAsset({
      documentId: document.id,
      sourcePath: path,
    })
    editor.value.setImage(asset.relativePath, '')
    autoSave.markDirty()
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
}

async function importMarkdown() {
  const path = await open({
    multiple: false,
    filters: [{ name: 'Markdown', extensions: ['md', 'markdown'] }],
  })

  if (!path || Array.isArray(path)) return

  try {
    const file = await readMarkdownFile(path)
    const parsed = parseMarkdownToDocument(file.text)

    if (parsed.warnings.length > 0) {
      const confirmed = window.confirm(
        `以下内容可能无法完整导入：\n\n${parsed.warnings.join('\n')}\n\n继续导入？`,
      )
      if (!confirmed) return
    }

    const created = await createDocument({
      title: file.filename.replace(/\.(md|markdown)$/i, '') || '导入的文档',
      folderId: workspace.activeFolder.value === 'all' || workspace.activeFolder.value === 'ungrouped'
        ? null
        : workspace.activeFolder.value,
      contentJson: parsed.contentJson,
    })

    await workspace.refresh()
    await workspace.openDocument(created.id)
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
}

async function exportMarkdown() {
  const document = workspace.activeDocument.value
  if (!document) return

  await autoSave.flush()

  const content =
    (editor.value?.getJSON() as unknown as Record<string, unknown> | undefined) ??
    document.contentJson
  const serialized = serializeDocumentToMarkdown(content)

  if (serialized.warnings.length > 0) {
    const confirmed = window.confirm(
      `导出前请注意：\n\n${serialized.warnings.join('\n')}\n\n继续导出？`,
    )
    if (!confirmed) return
  }

  const path = await save({
    defaultPath: `${sanitizeFilename(title.value || document.title)}.md`,
    filters: [{ name: 'Markdown', extensions: ['md'] }],
  })

  if (!path) return

  try {
    await exportMarkdownFile(path, serialized.markdown)
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
}

async function toggleVersions() {
  versionOpen.value = !versionOpen.value
  if (versionOpen.value) {
    await loadVersions()
  }
}

async function loadVersions() {
  const document = workspace.activeDocument.value
  if (!document) return

  versionsLoading.value = true
  try {
    versions.value = await listDocumentVersions(document.id, 50)
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  } finally {
    versionsLoading.value = false
  }
}

async function createManualVersion() {
  const document = workspace.activeDocument.value
  if (!document) return

  await autoSave.flush()

  try {
    await createDocumentVersion({
      id: document.id,
      baseRevision: baseRevision.value,
    })
    await loadVersions()
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
}

async function restoreVersion(version: DocumentVersionSummary) {
  const document = workspace.activeDocument.value
  if (!document) return

  if (!window.confirm(`恢复到版本 v${version.versionNumber}？当前内容会生成一个新的恢复版本。`)) {
    return
  }

  await autoSave.flush()

  try {
    const restored = await restoreDocumentVersion({
      id: document.id,
      versionId: version.id,
      baseRevision: baseRevision.value,
    })

    workspace.applySavedDocument(restored)
    baseRevision.value = restored.revision
    title.value = restored.title
    savedTitle.value = restored.title
    editorKey.value += 1
    autoSave.resetForDocument()
    await loadVersions()
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
}

async function reloadFromServer() {
  const id = documentId.value
  if (!id) return

  await workspace.openDocument(id)
  syncActiveDocument()
}

async function copyConflictToNewDocument() {
  const document = workspace.activeDocument.value
  const content = editor.value?.getJSON() as unknown as Record<string, unknown> | undefined
  if (!document || !content) return

  try {
    const created = await createDocument({
      title: `${document.title}（冲突副本）`,
      folderId: document.folderId,
      contentJson: content,
    })
    await workspace.refresh()
    await workspace.openDocument(created.id)
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
}

async function onMoveChange(event: Event) {
  const document = workspace.activeDocument.value
  if (!document) return

  const value = (event.target as HTMLSelectElement).value
  await workspace.moveDocumentToFolder(document.id, value || null)
}

async function deleteCurrentDocument() {
  const document = workspace.activeDocument.value
  if (!document) return

  if (!window.confirm(`将「${document.title}」移入回收站？`)) return
  await workspace.deleteActiveDocument()
}

function sanitizeFilename(value: string): string {
  return value.replace(/[\\/:*?"<>|]/g, '_').trim() || '未命名文档'
}
</script>

<template>
  <section class="flex h-full min-h-0">
    <WriterSidebar
      :folders="workspace.folders.value"
      :documents="workspace.documents.value"
      :active-folder="workspace.activeFolder.value"
      :show-trash="workspace.showTrash.value"
      :active-document-id="workspace.activeDocument.value?.id ?? null"
      :loading="workspace.loading.value"
      @select-folder="workspace.selectFolder"
      @toggle-trash="workspace.toggleTrash"
      @open-document="workspace.openDocument"
      @create-document="workspace.createNewDocument"
      @create-folder="workspace.createFolder"
      @rename-folder="workspace.renameFolder"
      @delete-folder="workspace.deleteFolder"
      @restore-document="workspace.restoreDocumentById"
      @purge-document="workspace.purgeDocumentById"
    />

    <main class="flex min-w-0 flex-1 flex-col bg-canvas">
      <div v-if="workspace.error.value" class="px-6 pt-4">
        <ErrorBanner :message="workspace.error.value" />
      </div>
      <div v-if="actionError" class="px-6 pt-4">
        <ErrorBanner :message="actionError" />
      </div>

      <template v-if="workspace.activeDocument.value">
        <header class="border-b border-line px-6 py-3">
          <div class="flex items-center gap-3">
            <input
              v-model="title"
              type="text"
              class="min-w-0 flex-1 border-0 bg-transparent text-lg font-semibold text-ink outline-none placeholder:text-ink/30"
              placeholder="无标题文档"
              @keydown.enter.prevent="commitTitle"
              @blur="commitTitle"
            />

            <select
              class="rounded border border-line bg-canvas px-2 py-1 text-xs text-ink/65 outline-none"
              :value="workspace.activeDocument.value.folderId ?? ''"
              title="移动文档"
              @change="onMoveChange"
            >
              <option value="">未分组</option>
              <option
                v-for="folder in workspace.folders.value"
                :key="folder.id"
                :value="folder.id"
              >
                {{ folder.name }}
              </option>
            </select>

            <button
              type="button"
              :class="buttonVariants('ghost', 'sm')"
              title="版本历史"
              @click="toggleVersions"
            >
              版本
            </button>
            <button
              type="button"
              :class="buttonVariants('ghost', 'sm')"
              @click="importMarkdown"
            >
              导入 MD
            </button>
            <button
              type="button"
              :class="buttonVariants('ghost', 'sm')"
              @click="exportMarkdown"
            >
              导出 MD
            </button>
            <button
              type="button"
              :class="buttonVariants('ghost', 'sm')"
              class="text-danger"
              @click="deleteCurrentDocument"
            >
              删除
            </button>
          </div>

          <div class="mt-2 flex items-center justify-between gap-4">
            <SaveStatus
              :status="autoSave.status.value"
              :label="autoSave.statusLabel.value"
              :error-message="autoSave.saveError.value?.message"
              :conflict-revision="autoSave.conflictRevision.value"
              @retry="autoSave.retry"
              @reload="reloadFromServer"
              @copy="copyConflictToNewDocument"
            />
            <span class="text-xs text-ink/35">
              {{ workspace.activeDocument.value.wordCount }} 字
            </span>
          </div>
        </header>

        <WriterToolbar
          :editor="editor"
          :tick="toolbarTick"
          @insert-image="insertImage"
        />

        <div class="flex min-h-0 flex-1">
          <WriterEditor
            :key="editorKey"
            :content="workspace.activeDocument.value.contentJson"
            @ready="onEditorReady"
            @update="onEditorUpdate"
            @selection-change="toolbarTick += 1"
          />

          <VersionHistoryPanel
            v-if="versionOpen"
            :versions="versions"
            :loading="versionsLoading"
            :current-revision="baseRevision"
            @close="versionOpen = false"
            @refresh="loadVersions"
            @create="createManualVersion"
            @restore="restoreVersion"
          />
        </div>
      </template>

      <div v-else class="flex flex-1 items-center justify-center px-8">
        <EmptyState
          title="选择一篇文档，或开始新的写作。"
          description="左侧可以创建文件夹、整理文档、进入回收站。写作内容会自动保存，并保留版本。"
        >
          <button
            type="button"
            :class="buttonVariants('primary', 'md')"
            class="mt-6"
            @click="workspace.createNewDocument"
          >
            新建文档
          </button>
        </EmptyState>
      </div>
    </main>
  </section>
</template>
