export const readerSelectionActions = [
  { id: 'copy', label: '复制' },
  { id: 'search', label: '搜索' },
  { id: 'citation', label: '引用' },
  { id: 'highlight', label: '高亮' },
  { id: 'excerpt', label: '摘录' },
  { id: 'annotate', label: '批注' },
  { id: 'note', label: '笔记' },
  { id: 'colorTerm', label: '上色' },
] as const

export type ReaderSelectionAction = (typeof readerSelectionActions)[number]['id']

const actionIds = readerSelectionActions.map((action) => action.id)

function isSelectionAction(value: unknown): value is ReaderSelectionAction {
  return typeof value === 'string' && (actionIds as readonly string[]).includes(value)
}

export const defaultSelectionActions: ReaderSelectionAction[] = [...actionIds]

/** 过滤未知动作、去重，并按固定顺序排列。 */
export function normalizeSelectionActions(raw: unknown): ReaderSelectionAction[] {
  if (!Array.isArray(raw)) return [...defaultSelectionActions]
  const selected = new Set(raw.filter(isSelectionAction))
  return actionIds.filter((id) => selected.has(id))
}
