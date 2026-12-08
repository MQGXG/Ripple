import { ref } from 'vue'

import {
  createDocument,
  deleteDocument,
  getDocument,
  listDocuments,
  moveDocument,
  purgeDocument,
  renameDocument,
  reorderDocuments,
  restoreDocument,
} from '@/features/writer/services/documents'
import {
  createDocumentFolder,
  deleteDocumentFolder,
  listDocumentFolders,
  renameDocumentFolder,
} from '@/features/writer/services/documentFolders'
import { toIpcError } from '@/services/ipc/invoke'
import type { DocumentDetail, DocumentFolder, DocumentSummary } from '@/types/app'

export type FolderScope = 'all' | 'ungrouped' | string

export function useWriterWorkspace(workId: string) {
  const folders = ref<DocumentFolder[]>([])
  const documents = ref<DocumentSummary[]>([])
  const activeFolder = ref<FolderScope>('all')
  const showTrash = ref(false)
  const activeDocument = ref<DocumentDetail | null>(null)
  const loading = ref(false)
  const error = ref<string | null>(null)

  async function refresh() {
    loading.value = true
    error.value = null

    try {
      const [nextFolders, nextDocuments] = await Promise.all([
        listDocumentFolders(workId),
        listDocuments(buildListFilter()),
      ])
      folders.value = nextFolders
      documents.value = nextDocuments
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      loading.value = false
    }
  }

  async function loadDocuments() {
    loading.value = true
    error.value = null

    try {
      documents.value = await listDocuments(buildListFilter())
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      loading.value = false
    }
  }

  async function selectFolder(scope: FolderScope) {
    activeFolder.value = scope
    showTrash.value = false
    activeDocument.value = null
    await loadDocuments()
  }

  async function setTrash(value: boolean) {
    if (showTrash.value === value) return
    showTrash.value = value
    activeDocument.value = null
    await loadDocuments()
  }

  async function openDocument(id: string) {
    loading.value = true
    error.value = null

    try {
      activeDocument.value = await getDocument(id)
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      loading.value = false
    }
  }

  async function createNewDocument(): Promise<DocumentDetail | null> {
    error.value = null

    try {
      const folderId =
        activeFolder.value === 'all' || activeFolder.value === 'ungrouped'
          ? null
          : activeFolder.value
      const created = await createDocument({ title: '无标题文档', folderId, workId })
      activeDocument.value = created
      await loadDocuments()
      return created
    } catch (cause) {
      error.value = toIpcError(cause).message
      return null
    }
  }

  async function renameActiveDocument(title: string): Promise<boolean> {
    if (!activeDocument.value) return false
    return renameDocumentById(activeDocument.value.id, title)
  }

  /** 按 ID 重命名；右键菜单可操作非当前章节。 */
  async function renameDocumentById(id: string, title: string): Promise<boolean> {
    try {
      const summary = await renameDocument(id, title)
      if (activeDocument.value?.id === id) {
        activeDocument.value = { ...activeDocument.value, ...summary }
      }
      replaceSummary(summary)
      return true
    } catch (cause) {
      error.value = toIpcError(cause).message
      return false
    }
  }

  async function moveDocumentToFolder(id: string, folderId: string | null) {
    try {
      const summary = await moveDocument(id, folderId)
      if (activeDocument.value?.id === id) {
        activeDocument.value = { ...activeDocument.value, ...summary }
      }
      replaceSummary(summary)
    } catch (cause) {
      error.value = toIpcError(cause).message
    }
  }

  /** 侧栏拖拽后先乐观更新，失败再恢复原顺序。 */
  async function reorderDocumentList(orderedIds: string[]) {
    const previous = documents.value
    const byId = new Map(previous.map((document) => [document.id, document]))
    const next = orderedIds
      .map((id) => byId.get(id))
      .filter((document): document is DocumentSummary => document !== undefined)

    if (next.length !== previous.length) return

    documents.value = next

    try {
      await reorderDocuments(workId, orderedIds)
    } catch (cause) {
      documents.value = previous
      error.value = toIpcError(cause).message
    }
  }

  async function deleteActiveDocument() {
    if (!activeDocument.value) return
    await deleteDocumentById(activeDocument.value.id)
  }

  /** 按 ID 软删除；右键菜单可操作非当前章节。 */
  async function deleteDocumentById(id: string): Promise<boolean> {
    try {
      await deleteDocument(id)
      if (activeDocument.value?.id === id) activeDocument.value = null
      await loadDocuments()
      return true
    } catch (cause) {
      error.value = toIpcError(cause).message
      return false
    }
  }

  async function restoreDocumentById(id: string) {
    try {
      activeDocument.value = await restoreDocument(id)
      showTrash.value = false
      await refresh()
    } catch (cause) {
      error.value = toIpcError(cause).message
    }
  }

  async function purgeDocumentById(id: string) {
    try {
      await purgeDocument(id)
      if (activeDocument.value?.id === id) activeDocument.value = null
      await loadDocuments()
    } catch (cause) {
      error.value = toIpcError(cause).message
    }
  }

  async function createFolder(name: string, parentId: string | null) {
    try {
      await createDocumentFolder({ workId, name, parentId })
      await refresh()
    } catch (cause) {
      error.value = toIpcError(cause).message
    }
  }

  async function renameFolder(id: string, name: string) {
    try {
      await renameDocumentFolder(id, name)
      await refresh()
    } catch (cause) {
      error.value = toIpcError(cause).message
    }
  }

  async function deleteFolder(id: string) {
    try {
      await deleteDocumentFolder(id)
      if (activeFolder.value === id) activeFolder.value = 'all'
      await refresh()
    } catch (cause) {
      error.value = toIpcError(cause).message
    }
  }

  function applySavedDocument(document: DocumentDetail) {
    activeDocument.value = document
    replaceSummary(summaryFromDetail(document))
  }

  function replaceSummary(summary: DocumentSummary) {
    const index = documents.value.findIndex((item) => item.id === summary.id)
    if (index >= 0) {
      documents.value[index] = summary
    }
  }

  function buildListFilter() {
    const folderId =
      activeFolder.value === 'all'
        ? undefined
        : activeFolder.value === 'ungrouped'
          ? null
          : activeFolder.value

    return {
      workId,
      folderId,
      status: showTrash.value ? ('deleted' as const) : ('active' as const),
      limit: 200,
    }
  }

  return {
    folders,
    documents,
    activeFolder,
    showTrash,
    activeDocument,
    loading,
    error,
    refresh,
    loadDocuments,
    selectFolder,
    setTrash,
    openDocument,
    createNewDocument,
    renameActiveDocument,
    renameDocumentById,
    moveDocumentToFolder,
    reorderDocumentList,
    deleteActiveDocument,
    deleteDocumentById,
    restoreDocumentById,
    purgeDocumentById,
    createFolder,
    renameFolder,
    deleteFolder,
    applySavedDocument,
  }
}

function summaryFromDetail(document: DocumentDetail): DocumentSummary {
  return {
    id: document.id,
    workId: document.workId,
    folderId: document.folderId,
    title: document.title,
    wordCount: document.wordCount,
    revision: document.revision,
    sortOrder: document.sortOrder,
    preview: document.contentText.slice(0, 200),
    createdAt: document.createdAt,
    updatedAt: document.updatedAt,
    deletedAt: document.deletedAt,
  }
}
