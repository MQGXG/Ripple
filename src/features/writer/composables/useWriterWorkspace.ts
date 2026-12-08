import { computed, ref } from 'vue'

import {
  createDocument,
  deleteDocument,
  getDocument,
  listDocumentTree,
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
import type { DocumentDetail, DocumentFolder, DocumentSummary, DocumentTreeItem } from '@/types/app'

export type FolderScope = 'all' | 'ungrouped' | string

export function useWriterWorkspace(workId: string) {
  const folders = ref<DocumentFolder[]>([])
  const allDocuments = ref<DocumentSummary[]>([])
  const query = ref('')
  const activeFolder = ref<FolderScope>('all')
  const showTrash = ref(false)
  const activeDocument = ref<DocumentDetail | null>(null)
  const loading = ref(false)
  const error = ref<string | null>(null)

  /** 当前作用域内的章节；搜索只在本地过滤，不重新请求后端。 */
  const documents = computed(() => filterByQuery(allDocuments.value, query.value))

  async function refresh() {
    loading.value = true
    error.value = null

    try {
      const [nextFolders, nextDocuments] = await Promise.all([
        listDocumentFolders(workId),
        loadVisibleDocuments(),
      ])
      folders.value = nextFolders
      allDocuments.value = nextDocuments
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
      allDocuments.value = await loadVisibleDocuments()
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      loading.value = false
    }
  }

  /** 回收站仍用分页列表；活动章节使用轻量目录，避免长作品被 200/500 截断。 */
  async function loadVisibleDocuments(): Promise<DocumentSummary[]> {
    if (showTrash.value) {
      return listDocuments({ workId, status: 'deleted', limit: 500 })
    }

    const tree = await listDocumentTree(workId)
    return filterByFolder(tree.map(treeItemToSummary), activeFolder.value)
  }

  async function selectFolder(scope: FolderScope) {
    activeFolder.value = scope
    showTrash.value = false
    activeDocument.value = null
    query.value = ''
    await loadDocuments()
  }

  async function setTrash(value: boolean) {
    if (showTrash.value === value) return
    showTrash.value = value
    activeDocument.value = null
    query.value = ''
    await loadDocuments()
  }

  async function openDocument(id: string) {
    await openDocumentInWork(id)
  }

  /** 打开章节；传入作品 ID 时拒绝跨作品打开，避免搜索结果越界。 */
  async function openDocumentInWork(id: string, expectedWorkId?: string): Promise<boolean> {
    loading.value = true
    error.value = null

    try {
      const document = await getDocument(id)

      if (expectedWorkId && document.workId !== expectedWorkId) {
        error.value = '章节不属于当前作品'
        return false
      }

      activeDocument.value = document
      return true
    } catch (cause) {
      error.value = toIpcError(cause).message
      return false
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
      query.value = ''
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

  /** 本地预览当前文档的标题/字数，不写库；用于输入时即时同步左侧列表。 */
  function previewActiveDocument(patch: { title?: string; wordCount?: number }) {
    const active = activeDocument.value
    if (!active) return

    const next = { ...active, ...patch }
    activeDocument.value = next
    replaceSummary(summaryFromDetail(next))
  }

  async function moveDocumentToFolder(id: string, folderId: string | null) {
    try {
      const summary = await moveDocument(id, folderId)
      if (activeDocument.value?.id === id) {
        activeDocument.value = { ...activeDocument.value, ...summary }
      }
      // 移动后重新按当前文件夹过滤，避免章节留在原文件夹列表里。
      await loadDocuments()
    } catch (cause) {
      error.value = toIpcError(cause).message
    }
  }

  /** 侧栏拖拽后先乐观更新，失败再恢复原顺序。 */
  async function reorderDocumentList(orderedIds: string[]) {
    if (showTrash.value || query.value.trim()) return

    const previous = allDocuments.value
    const byId = new Map(previous.map((document) => [document.id, document]))
    const next = orderedIds
      .map((id) => byId.get(id))
      .filter((document): document is DocumentSummary => document !== undefined)

    if (next.length !== previous.length) return

    allDocuments.value = next

    try {
      await reorderDocuments(workId, orderedIds)
    } catch (cause) {
      allDocuments.value = previous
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
      query.value = ''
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
      query.value = ''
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
    const index = allDocuments.value.findIndex((item) => item.id === summary.id)
    if (index >= 0) {
      allDocuments.value[index] = summary
    }
  }

  return {
    folders,
    documents,
    query,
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
    openDocumentInWork,
    createNewDocument,
    renameActiveDocument,
    renameDocumentById,
    previewActiveDocument,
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

function filterByFolder(documents: DocumentSummary[], scope: FolderScope): DocumentSummary[] {
  if (scope === 'all') return documents
  if (scope === 'ungrouped') return documents.filter((document) => document.folderId === null)
  return documents.filter((document) => document.folderId === scope)
}

function filterByQuery(documents: DocumentSummary[], query: string): DocumentSummary[] {
  const keyword = query.trim().toLocaleLowerCase('zh-CN')
  if (!keyword) return documents
  return documents.filter((document) => document.title.toLocaleLowerCase('zh-CN').includes(keyword))
}

function treeItemToSummary(item: DocumentTreeItem): DocumentSummary {
  return {
    id: item.id,
    workId: item.workId,
    folderId: item.folderId,
    title: item.title,
    wordCount: item.wordCount,
    revision: 0,
    sortOrder: item.sortOrder,
    preview: '',
    createdAt: item.createdAt,
    updatedAt: item.updatedAt,
    deletedAt: null,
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
