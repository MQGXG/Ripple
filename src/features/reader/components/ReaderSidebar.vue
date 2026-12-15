<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { RouterLink } from 'vue-router'
import Button from '@/components/ui/Button.vue'
import SidebarResizeHandle from '@/components/ui/SidebarResizeHandle.vue'
import { useScrollBatch } from '@/composables/useScrollBatch'
import { useResizableWidth } from '@/composables/useResizableWidth'
import ReaderIcon from '@/features/reader/components/ReaderIcon.vue'
import type {
  Bookmark,
  Excerpt,
  Highlight,
  HighlightAnnotation,
  ReaderNote,
  TermHighlight,
} from '@/types/app'
import type { ReaderTocItem } from '@/features/reader/services/readerAdapter'
import type { ReaderExcerptItem, ReaderNoteGroup, ReaderSidebarTab } from './readerSidebarTypes'
import { termColorVar } from '@/theme/termColors'

interface HighlightGroup {
  key: string
  label: string
  items: Highlight[]
}

type DetailKind = 'excerpt' | 'note' | 'highlight'

interface DetailTarget {
  kind: DetailKind
  id: string
}

/** 详情态的统一展示模型；全文只在详情态渲染，列表卡片恒定高度。 */
interface DetailView {
  kind: DetailKind
  label: string
  content: string
  quote: string | null
  note: string | null
  tags: string[]
  color: string | null
  annotations: HighlightAnnotation[]
  editing: boolean
  excerpt: Excerpt | null
  noteItem: ReaderNote | null
  highlight: Highlight | null
}

const props = defineProps<{
  tab: ReaderSidebarTab
  tocItems: ReaderTocItem[]
  activeTocId: string | null
  bookmarks: Bookmark[]
  highlightGroups: HighlightGroup[]
  excerptItems: ReaderExcerptItem[]
  readerNotes: ReaderNote[]
  readerNoteGroups: ReaderNoteGroup[]
  readerNoteBusy: boolean
  readerNoteError: string | null
  editingReaderNoteId: string | null
  readerNoteDraft: string
  termGroups: TermHighlight[]
  contentColorEnabled: boolean
  termBusy: boolean
  termError: string | null
  highlightColors: Array<{ name: string; hex: string }>
  bookmarkBusy: boolean
  canBookmark: boolean
  highlightBusy: boolean
  excerptBusy: boolean
  bookmarkError: string | null
  highlightError: string | null
  excerptError: string | null
  editingHighlightId: string | null
  annotationDraft: string
  editingExcerptId: string | null
  excerptNoteDraft: string
  /** 新建笔记后用于滚动定位的条目；不参与编辑态。 */
  revealReaderNoteId?: string | null
}>()

const emit = defineEmits<{
  'update:tab': [tab: ReaderSidebarTab]
  close: []
  selectToc: [item: ReaderTocItem]
  locateCurrent: []
  addBookmark: []
  selectBookmark: [bookmark: Bookmark]
  deleteBookmark: [bookmark: Bookmark]
  selectHighlight: [highlight: Highlight]
  deleteHighlight: [highlight: Highlight]
  selectExcerpt: [excerpt: Excerpt]
  deleteExcerpt: [excerpt: Excerpt]
  'update:annotationDraft': [value: string]
  'update:excerptNoteDraft': [value: string]
  'update:readerNoteDraft': [value: string]
  editExcerpt: [excerpt: Excerpt]
  editHighlight: [highlight: Highlight]
  cancelExcerptNote: []
  cancelReaderNoteEdit: []
  cancelAnnotationEdit: []
  saveAnnotation: [highlight: Highlight]
  saveExcerptNote: [excerpt: Excerpt]
  selectReaderNote: [note: ReaderNote]
  editReaderNote: [note: ReaderNote]
  deleteReaderNote: [note: ReaderNote]
  saveReaderNote: [note: ReaderNote]
  removeAnnotation: [highlight: Highlight, annotation: HighlightAnnotation]
  updateHighlightColor: [highlight: Highlight, color: string]
  createTermGroup: []
  editTermGroup: [group: TermHighlight]
  deleteTermGroup: [group: TermHighlight]
  selectTermGroup: [group: TermHighlight]
  mergeTermGroups: []
  importTermGroups: []
  exportTermGroups: []
  toggleContentColor: []
  resize: [width: number]
}>()

const SIDEBAR_MIN_WIDTH = 260
const SIDEBAR_MAX_WIDTH = 480
const {
  width: sidebarWidth,
  resizing,
  onPointerDown: onResizePointerDown,
  onNudge: onResizeNudge,
} = useResizableWidth({
  storageKey: 'ripple.reader.sidebar.width',
  defaultWidth: 320,
  min: SIDEBAR_MIN_WIDTH,
  max: SIDEBAR_MAX_WIDTH,
  side: 'left',
})

watch(
  sidebarWidth,
  (width) => emit('resize', width),
  { immediate: true },
)

const listRef = ref<HTMLElement | null>(null)
const sentinelRef = ref<HTMLElement | null>(null)
const termQuery = ref('')
const listQuery = ref('')
const detail = ref<DetailTarget | null>(null)

/** 页内筛选先于分批执行，避免上千条时靠滚动找内容。 */
const filteredExcerptItems = computed(() => {
  const query = listQuery.value.trim().toLowerCase()
  if (!query) return props.excerptItems

  return props.excerptItems.filter(
    (item) =>
      item.excerpt.content.toLowerCase().includes(query) ||
      (item.excerpt.note ?? '').toLowerCase().includes(query) ||
      item.label.toLowerCase().includes(query),
  )
})

const filteredNoteGroups = computed(() => {
  const query = listQuery.value.trim().toLowerCase()
  if (!query) return props.readerNoteGroups

  return props.readerNoteGroups
    .map((group) => ({
      key: group.key,
      label: group.label,
      notes: group.notes.filter(
        (note) =>
          note.content.toLowerCase().includes(query) ||
          note.quote.toLowerCase().includes(query) ||
          group.label.toLowerCase().includes(query),
      ),
    }))
    .filter((group) => group.notes.length > 0)
})

const filteredHighlightGroups = computed(() => {
  const query = listQuery.value.trim().toLowerCase()
  if (!query) return props.highlightGroups

  return props.highlightGroups
    .map((group) => ({
      key: group.key,
      label: group.label,
      items: group.items.filter(
        (highlight) =>
          highlight.selectedText.toLowerCase().includes(query) ||
          highlight.annotations.some((annotation) =>
            annotation.content.toLowerCase().includes(query),
          ) ||
          group.label.toLowerCase().includes(query),
      ),
    }))
    .filter((group) => group.items.length > 0)
})

const filteredNoteCount = computed(() =>
  filteredNoteGroups.value.reduce((total, group) => total + group.notes.length, 0),
)
const filteredHighlightCount = computed(() =>
  filteredHighlightGroups.value.reduce((total, group) => total + group.items.length, 0),
)

const batchTotal = computed(() => {
  if (props.tab === 'excerpts') return filteredExcerptItems.value.length
  if (props.tab === 'notes') return filteredNoteCount.value
  if (props.tab === 'highlights') return filteredHighlightCount.value
  return 0
})

const { shownCount, hasMore, loadMore, visibleCount } = useScrollBatch({
  total: () => (detail.value ? 0 : batchTotal.value),
  resetKey: () => [props.tab, listQuery.value, batchTotal.value, detail.value?.id],
  sentinel: sentinelRef,
  root: listRef,
  batchSize: 30,
  rootMargin: '400px',
})

const visibleExcerptItems = computed(() => filteredExcerptItems.value.slice(0, shownCount.value))

const tabs = computed(() => [
  { id: 'toc' as const, label: '目录', count: props.tocItems.length },
  { id: 'bookmarks' as const, label: '书签', count: props.bookmarks.length },
  {
    id: 'highlights' as const,
    label: '标注',
    count: props.highlightGroups.reduce((total, group) => total + group.items.length, 0),
  },
  { id: 'excerpts' as const, label: '摘录', count: props.excerptItems.length },
  { id: 'notes' as const, label: '笔记', count: props.readerNotes.length },
  { id: 'terms' as const, label: '高亮词', count: props.termGroups.length },
])

const totalHighlights = computed(() =>
  props.highlightGroups.reduce((total, group) => total + group.items.length, 0),
)

const filteredTermGroups = computed(() => {
  const query = termQuery.value.trim().toLowerCase()
  if (!query) return props.termGroups

  return props.termGroups.filter((group) =>
    group.terms.some((term) => term.toLowerCase().includes(query)),
  )
})

function sliceNoteGroups(limit: number): ReaderNoteGroup[] {
  let left = limit
  const result: ReaderNoteGroup[] = []

  for (const group of filteredNoteGroups.value) {
    if (left <= 0) break
    const notes = group.notes.slice(0, left)
    result.push({ key: group.key, label: group.label, notes })
    left -= notes.length
  }

  return result
}

function sliceHighlightGroups(limit: number): HighlightGroup[] {
  let left = limit
  const result: HighlightGroup[] = []

  for (const group of filteredHighlightGroups.value) {
    if (left <= 0) break
    const items = group.items.slice(0, left)
    result.push({ key: group.key, label: group.label, items })
    left -= items.length
  }

  return result
}

const visibleNoteGroups = computed(() => sliceNoteGroups(shownCount.value))
const visibleHighlightGroups = computed(() => sliceHighlightGroups(shownCount.value))

/** 详情数据每次从当前列表派生，数据更新后详情不会持有过期快照。 */
const detailView = computed<DetailView | null>(() => {
  const target = detail.value
  if (!target) return null
  const id = target.id

  if (target.kind === 'excerpt') {
    const item = filteredExcerptItems.value.find((entry) => entry.excerpt.id === id)
    if (!item) return null

    return {
      kind: 'excerpt',
      label: item.label,
      content: item.excerpt.content,
      quote: null,
      note: item.excerpt.note,
      tags: item.excerpt.tags.map((tag) => tag.name),
      color: null,
      annotations: [],
      editing: props.editingExcerptId === id,
      excerpt: item.excerpt,
      noteItem: null,
      highlight: null,
    }
  }

  if (target.kind === 'note') {
    const note = props.readerNotes.find((entry) => entry.id === id)
    const group = filteredNoteGroups.value.find((entry) =>
      entry.notes.some((item) => item.id === id),
    )
    if (!note) return null

    return {
      kind: 'note',
      label: group?.label ?? '笔记',
      content: note.content,
      quote: note.quote,
      note: null,
      tags: [],
      color: null,
      annotations: [],
      editing: props.editingReaderNoteId === id,
      excerpt: null,
      noteItem: note,
      highlight: null,
    }
  }

  const highlight = filteredHighlightGroups.value
    .flatMap((group) => group.items)
    .find((item) => item.id === id)
  const group = filteredHighlightGroups.value.find((entry) =>
    entry.items.some((item) => item.id === id),
  )
  if (!highlight) return null

  return {
    kind: 'highlight',
    label: group?.label ?? '标注',
    content: highlight.selectedText,
    quote: null,
    note: null,
    tags: [],
    color: highlight.color,
    annotations: highlight.annotations,
    editing: props.editingHighlightId === id,
    excerpt: null,
    noteItem: null,
    highlight,
  }
})

const detailError = computed(() => {
  const view = detailView.value
  if (!view) return null
  if (view.kind === 'excerpt') return props.excerptError
  if (view.kind === 'note') return props.readerNoteError
  return props.highlightError
})

const detailSaveDisabled = computed(() => {
  const view = detailView.value
  if (!view) return true
  if (view.kind === 'excerpt') return props.excerptBusy
  if (view.kind === 'note') return props.readerNoteBusy
  return props.highlightBusy || !props.annotationDraft.trim()
})

function openDetail(kind: DetailKind, id: string) {
  detail.value = { kind, id }
}

/** 编辑态统一由父层 composable 的 editingId 驱动，保存失败时不会丢失草稿。 */
function cancelDetailEdit() {
  const view = detailView.value
  if (!view) return
  if (view.kind === 'excerpt') emit('cancelExcerptNote')
  else if (view.kind === 'note') emit('cancelReaderNoteEdit')
  else emit('cancelAnnotationEdit')
}

function closeDetail() {
  if (detailView.value?.editing) cancelDetailEdit()
  detail.value = null
}

/** 编辑只在可停留的详情态里进行，hover 预览不承担编辑。 */
function startDetailEdit() {
  const view = detailView.value
  if (!view) return

  if (view.kind === 'excerpt' && view.excerpt) emit('editExcerpt', view.excerpt)
  else if (view.kind === 'note' && view.noteItem) emit('editReaderNote', view.noteItem)
  else if (view.kind === 'highlight' && view.highlight) emit('editHighlight', view.highlight)
}

function goOriginal() {
  const view = detailView.value
  if (!view) return
  if (view.excerpt) emit('selectExcerpt', view.excerpt)
  else if (view.noteItem) emit('selectReaderNote', view.noteItem)
  else if (view.highlight) emit('selectHighlight', view.highlight)
}

function deleteDetail() {
  const view = detailView.value
  if (!view) return
  if (view.excerpt) emit('deleteExcerpt', view.excerpt)
  else if (view.noteItem) emit('deleteReaderNote', view.noteItem)
  else if (view.highlight) emit('deleteHighlight', view.highlight)
  closeDetail()
}

function saveDetail() {
  const view = detailView.value
  if (!view) return
  if (view.excerpt) emit('saveExcerptNote', view.excerpt)
  else if (view.noteItem) emit('saveReaderNote', view.noteItem)
  else if (view.highlight) emit('saveAnnotation', view.highlight)
}

function removeDetailAnnotation(annotation: HighlightAnnotation) {
  const highlight = detailView.value?.highlight
  if (highlight) emit('removeAnnotation', highlight, annotation)
}

function changeDetailColor(color: string) {
  const highlight = detailView.value?.highlight
  if (highlight) emit('updateHighlightColor', highlight, color)
}

function highlightHex(name: string | null): string {
  return (
    props.highlightColors.find((color) => color.name === name)?.hex ??
    props.highlightColors[0]?.hex ??
    ''
  )
}

function termScopeLabel(group: TermHighlight): string {
  return group.bookId ? '本书' : '全局'
}

function onAnnotationInput(event: Event) {
  emit('update:annotationDraft', (event.target as HTMLTextAreaElement).value)
}

function onExcerptNoteInput(event: Event) {
  emit('update:excerptNoteDraft', (event.target as HTMLTextAreaElement).value)
}

function onReaderNoteInput(event: Event) {
  emit('update:readerNoteDraft', (event.target as HTMLTextAreaElement).value)
}

async function scrollActiveIntoView() {
  await nextTick()
  const active = listRef.value?.querySelector<HTMLElement>('[data-active="true"]')

  if (active) {
    active.scrollIntoView({ block: 'center' })
  }
}

function locateCurrent() {
  void scrollActiveIntoView()
  emit('locateCurrent')
}

watch(
  () => [props.tab, props.activeTocId] as const,
  () => {
    if (props.tab === 'toc') {
      void scrollActiveIntoView()
    }
  },
  { immediate: true },
)

watch(
  () => props.tab,
  () => {
    if (detailView.value?.editing) cancelDetailEdit()
    detail.value = null
    listQuery.value = ''
  },
)

watch(detail, () => {
  void nextTick(() => listRef.value?.scrollTo?.({ top: 0 }))
})

/** 计算当前正在编辑的条目在可见筛选结果中的扁平下标。 */
function editingItemIndex(): number {
  if (props.tab === 'excerpts' && props.editingExcerptId) {
    return filteredExcerptItems.value.findIndex((item) => item.excerpt.id === props.editingExcerptId)
  }

  if (props.tab === 'notes' && props.editingReaderNoteId) {
    let index = 0
    for (const group of filteredNoteGroups.value) {
      for (const note of group.notes) {
        if (note.id === props.editingReaderNoteId) return index
        index += 1
      }
    }
    return -1
  }

  if (props.tab === 'highlights' && props.editingHighlightId) {
    let index = 0
    for (const group of filteredHighlightGroups.value) {
      for (const highlight of group.items) {
        if (highlight.id === props.editingHighlightId) return index
        index += 1
      }
    }
    return -1
  }

  return -1
}

/**
 * 新建或打开某条编辑后，把目标卡片滚入视口并聚焦输入框。
 * 若目标在分批渲染范围之外（例如第 31 条之后的新批注），先补齐批次再展示。
 */
async function revealEditingCard(): Promise<void> {
  const editingId =
    props.tab === 'excerpts'
      ? props.editingExcerptId
      : props.tab === 'notes'
        ? props.editingReaderNoteId
        : props.tab === 'highlights'
          ? props.editingHighlightId
          : null
  if (!editingId) return

  const index = editingItemIndex()
  if (index >= 0 && index >= visibleCount.value) {
    visibleCount.value = Math.min(batchTotal.value, index + 1)
  }

  await nextTick()
  const card = listRef.value?.querySelector<HTMLElement>('[data-editing-card="true"]')
  if (!card) return

  card.scrollIntoView?.({ block: 'nearest' })
  card.querySelector<HTMLTextAreaElement>('textarea')?.focus()
}

watch(
  () =>
    [
      props.tab,
      props.editingExcerptId,
      props.editingReaderNoteId,
      props.editingHighlightId,
    ] as const,
  () => {
    if (detailView.value) return
    void revealEditingCard()
  },
  { immediate: true, flush: 'post' },
)

/** 新建笔记保存后滚到新条目，避免追加在列表末尾时看不到。 */
async function revealCreatedNote(): Promise<void> {
  const noteId = props.revealReaderNoteId ?? null
  if (props.tab !== 'notes' || !noteId || detailView.value) return

  let index = 0
  let found = -1
  for (const group of filteredNoteGroups.value) {
    for (const note of group.notes) {
      if (note.id === noteId) found = index
      index += 1
    }
  }
  if (found >= 0 && found >= visibleCount.value) {
    visibleCount.value = Math.min(batchTotal.value, found + 1)
  }

  await nextTick()
  const card = Array.from(
    listRef.value?.querySelectorAll<HTMLElement>('[data-note-id]') ?? [],
  ).find((element) => element.dataset.noteId === noteId)
  card?.scrollIntoView?.({ block: 'nearest' })
}

watch(
  () => [props.tab, props.revealReaderNoteId ?? null] as const,
  () => {
    void revealCreatedNote()
  },
  { immediate: true, flush: 'post' },
)
</script>

<template>
  <aside
    class="chrome-scope absolute inset-y-0 left-0 z-20 flex flex-col border-r border-line bg-sidebar"
    :class="{ 'select-none': resizing }"
    :style="{ width: `${sidebarWidth}px`, maxWidth: '100vw' }"
  >
    <header class="flex items-start gap-1 border-b border-line p-2">
      <div class="grid min-w-0 flex-1 grid-cols-3 gap-1">
        <button
          v-for="item in tabs"
          :key="item.id"
          type="button"
          class="flex items-center justify-center gap-1 whitespace-nowrap rounded px-1 py-1.5 text-xs transition"
          :class="
            tab === item.id
              ? 'bg-accent/10 font-medium text-accent'
              : 'text-ink/55 hover:bg-surface-muted hover:text-ink'
          "
          @click="emit('update:tab', item.id)"
        >
          {{ item.label }}
          <span class="tabular-nums text-ink/35">{{ item.count }}</span>
        </button>
      </div>
      <button
        type="button"
        class="flex h-7 w-7 shrink-0 items-center justify-center rounded text-ink/40 transition hover:bg-surface-muted hover:text-ink"
        title="关闭侧栏"
        aria-label="关闭侧栏"
        @click="emit('close')"
      >
        <ReaderIcon name="close" />
      </button>
    </header>

    <div ref="listRef" class="min-h-0 flex-1 overflow-y-auto p-3">
      <input
        v-if="!detailView && (tab === 'excerpts' || tab === 'notes' || tab === 'highlights')"
        v-model="listQuery"
        type="search"
        placeholder="筛选当前页签…"
        aria-label="筛选当前页签"
        class="mb-3 w-full rounded-md border border-line bg-surface/70 px-2.5 py-1.5 text-xs outline-none focus:border-accent"
      />

      <template v-if="detailView">
        <div class="space-y-3" data-sidebar-detail>
          <button
            type="button"
            class="flex items-center gap-1 text-xs text-accent transition hover:underline"
            @click="closeDetail"
          >
            <ReaderIcon name="arrow-left" class="h-3.5 w-3.5" />
            返回列表
          </button>

          <p
            v-if="detailError"
            class="rounded border border-danger/30 bg-danger-soft px-2 py-1 text-[11px] text-danger"
          >
            {{ detailError }}
          </p>

          <div class="flex items-center justify-between gap-2">
            <span class="min-w-0 truncate text-[11px] tracking-wide text-ink/35">
              {{ detailView.label }}
            </span>
            <span class="shrink-0 text-[11px] tabular-nums text-ink/30">
              {{ detailView.content.length }} 字
            </span>
          </div>

          <p
            v-if="detailView.quote"
            class="whitespace-pre-wrap break-words rounded border-l-2 border-accent/40 bg-surface-muted/40 px-2 py-1.5 text-xs leading-5 text-ink/55"
          >
            {{ detailView.quote }}
          </p>

          <p class="whitespace-pre-wrap break-words text-sm leading-7 text-ink/80">
            {{ detailView.content }}
          </p>

          <p
            v-if="detailView.note"
            class="whitespace-pre-wrap break-words rounded bg-surface-muted/60 px-2 py-1.5 text-xs leading-5 text-ink/60"
          >
            <span class="text-ink/35">备注 · </span>{{ detailView.note }}
          </p>

          <div v-if="detailView.tags.length" class="flex flex-wrap gap-1">
            <span
              v-for="tag in detailView.tags"
              :key="tag"
              class="rounded-full border border-line px-1.5 py-0.5 text-[10px] text-ink/45"
            >
              {{ tag }}
            </span>
          </div>

          <div v-if="detailView.color" class="flex items-center gap-1.5">
            <span
              class="h-2 w-2 rounded-full"
              :style="{ backgroundColor: highlightHex(detailView.color) }"
            ></span>
            <span class="text-[11px] uppercase tracking-wide text-ink/35">
              {{ detailView.color }}
            </span>
          </div>

          <div v-if="detailView.annotations.length" class="space-y-1">
            <p
              v-for="annotation in detailView.annotations"
              :key="annotation.id"
              class="whitespace-pre-wrap break-words rounded bg-surface-muted/60 px-2 py-1 text-xs leading-5 text-ink/60"
            >
              {{ annotation.content }}
              <button
                type="button"
                class="ml-1 inline-flex h-4 w-4 items-center justify-center rounded text-ink/30 transition hover:bg-danger-soft hover:text-danger"
                title="删除批注"
                aria-label="删除批注"
                @click="removeDetailAnnotation(annotation)"
              >
                <ReaderIcon name="close" class="h-3 w-3" />
              </button>
            </p>
          </div>

          <div v-if="detailView.editing" class="space-y-2 border-t border-line pt-3">
            <textarea
              v-if="detailView.kind === 'excerpt'"
              :value="excerptNoteDraft"
              rows="6"
              class="w-full rounded border border-line bg-surface/70 px-2 py-1 text-sm outline-none focus:border-accent"
              placeholder="写备注…"
              @input="onExcerptNoteInput"
            ></textarea>
            <textarea
              v-else-if="detailView.kind === 'note'"
              :value="readerNoteDraft"
              rows="6"
              class="w-full rounded border border-line bg-surface/70 px-2 py-1 text-sm outline-none focus:border-accent"
              placeholder="修改笔记…"
              @input="onReaderNoteInput"
            ></textarea>
            <textarea
              v-else
              :value="annotationDraft"
              rows="6"
              class="w-full rounded border border-line bg-surface/70 px-2 py-1 text-sm outline-none focus:border-accent"
              placeholder="写批注…"
              @input="onAnnotationInput"
            ></textarea>
            <div class="flex items-center justify-between gap-2">
              <div v-if="detailView.kind === 'highlight'" class="flex gap-1">
                <button
                  v-for="color in highlightColors"
                  :key="color.name"
                  type="button"
                  class="h-5 w-5 rounded-full border"
                  :class="detailView.color === color.name ? 'border-ink/50' : 'border-transparent'"
                  :style="{ backgroundColor: color.hex }"
                  :title="color.name"
                  @click="changeDetailColor(color.name)"
                ></button>
              </div>
              <div class="ml-auto flex items-center gap-2">
                <button
                  type="button"
                  class="rounded px-1.5 py-0.5 text-xs text-ink/45 transition hover:bg-surface-muted hover:text-ink disabled:opacity-40"
                  :disabled="highlightBusy || excerptBusy || readerNoteBusy"
                  @click="cancelDetailEdit"
                >
                  取消
                </button>
                <Button size="sm" :disabled="detailSaveDisabled" @click="saveDetail">
                  保存
                </Button>
              </div>
            </div>
          </div>

          <div class="flex flex-wrap items-center gap-2 border-t border-line pt-3">
            <Button size="sm" variant="secondary" @click="goOriginal">
              <ReaderIcon name="arrow-left" class="mr-1 inline h-3.5 w-3.5" />
              返回原文
            </Button>
            <button
              v-if="!detailView.editing"
              type="button"
              class="inline-flex items-center gap-1 rounded px-1.5 py-0.5 text-xs text-ink/40 transition hover:bg-surface-muted hover:text-ink"
              @click="startDetailEdit"
            >
              <ReaderIcon name="edit" class="h-3.5 w-3.5" />
              编辑
            </button>
            <button
              type="button"
              class="inline-flex items-center gap-1 rounded px-1.5 py-0.5 text-xs text-ink/40 transition hover:bg-danger-soft hover:text-danger"
              @click="deleteDetail"
            >
              <ReaderIcon name="trash" class="h-3.5 w-3.5" />
              删除
            </button>
          </div>
        </div>
      </template>

      <template v-else-if="tab === 'toc'">
        <p v-if="tocItems.length === 0" class="px-2 py-6 text-center text-sm text-ink/45">
          这本书没有目录。
        </p>
        <ul v-else class="space-y-1">
          <li v-for="item in tocItems" :key="item.id">
            <button
              type="button"
              class="w-full rounded py-1.5 pr-2 text-left text-sm text-ink/75 transition hover:bg-surface-muted hover:text-ink"
              :class="item.id === activeTocId ? 'bg-accent/10 font-medium text-accent' : ''"
              :data-active="item.id === activeTocId"
              :style="{ paddingLeft: `${8 + item.level * 12}px` }"
              @click="emit('selectToc', item)"
            >
              {{ item.label }}
            </button>
          </li>
        </ul>
      </template>

      <template v-else-if="tab === 'bookmarks'">
        <Button
          class="w-full"
          :disabled="bookmarkBusy || !canBookmark"
          @click="emit('addBookmark')"
        >
          {{ bookmarkBusy ? '添加中…' : '添加当前位置' }}
        </Button>

        <p v-if="bookmarkError" class="mt-2 text-xs text-danger">{{ bookmarkError }}</p>
        <p v-if="bookmarks.length === 0" class="px-2 py-8 text-center text-sm text-ink/45">
          还没有书签。
        </p>
        <ul v-else class="mt-3 space-y-1">
          <li v-for="bookmark in bookmarks" :key="bookmark.id" class="flex items-start gap-2">
            <button
              type="button"
              class="min-w-0 flex-1 rounded px-2 py-1.5 text-left text-sm text-ink/75 transition hover:bg-surface-muted hover:text-ink"
              @click="emit('selectBookmark', bookmark)"
            >
              <span class="block truncate">{{ bookmark.label ?? '未命名书签' }}</span>
              <span class="block text-[11px] text-ink/35">
                {{ bookmark.createdAt.slice(0, 16).replace('T', ' ') }}
              </span>
            </button>
            <button
              type="button"
              class="mt-1 flex h-6 w-6 shrink-0 items-center justify-center rounded text-ink/35 transition hover:bg-danger-soft hover:text-danger"
              title="删除书签"
              aria-label="删除书签"
              @click="emit('deleteBookmark', bookmark)"
            >
              <ReaderIcon name="trash" class="h-3.5 w-3.5" />
            </button>
          </li>
        </ul>
      </template>

      <template v-else-if="tab === 'excerpts'">
        <p v-if="excerptError" class="mb-2 text-xs text-danger">{{ excerptError }}</p>
        <p v-if="excerptItems.length === 0" class="px-2 py-8 text-center text-sm text-ink/45">
          选中正文后点「摘录」，或到知微查看全部。
        </p>
        <p
          v-else-if="filteredExcerptItems.length === 0"
          class="px-2 py-8 text-center text-sm text-ink/45"
        >
          没有匹配的摘录，换个词试试。
        </p>
        <div v-else class="space-y-3">
          <ul class="space-y-2">
            <li
              v-for="item in visibleExcerptItems"
              :key="item.excerpt.id"
              class="rounded-md border border-line p-2 [content-visibility:auto] [contain-intrinsic-size:auto_134px]"
              :data-editing-card="editingExcerptId === item.excerpt.id ? 'true' : undefined"
            >
              <span class="block min-w-0 truncate text-[11px] tracking-wide text-ink/35">
                {{ item.label }}
              </span>
              <p
                class="mt-1 min-h-[72px] line-clamp-3 whitespace-pre-wrap break-words text-sm leading-6 text-ink/75"
              >
                {{ item.excerpt.content }}
              </p>
              <div class="mt-1.5 flex items-center gap-0.5">
                <button
                  type="button"
                  class="flex h-6 w-6 items-center justify-center rounded text-accent transition hover:bg-accent/10"
                  title="查看全文"
                  aria-label="查看全文"
                  @click="openDetail('excerpt', item.excerpt.id)"
                >
                  <ReaderIcon name="eye" class="h-3.5 w-3.5" />
                </button>
                <button
                  type="button"
                  class="flex h-6 w-6 items-center justify-center rounded text-ink/40 transition hover:bg-surface-muted hover:text-ink"
                  title="回到原文"
                  aria-label="回到原文"
                  @click="emit('selectExcerpt', item.excerpt)"
                >
                  <ReaderIcon name="arrow-left" class="h-3.5 w-3.5" />
                </button>
                <button
                  type="button"
                  class="flex h-6 w-6 items-center justify-center rounded text-ink/40 transition hover:bg-danger-soft hover:text-danger"
                  title="删除摘录"
                  aria-label="删除摘录"
                  @click="emit('deleteExcerpt', item.excerpt)"
                >
                  <ReaderIcon name="trash" class="h-3.5 w-3.5" />
                </button>
                <span
                  v-if="item.excerpt.content.length > 120"
                  class="ml-auto text-[10px] tabular-nums text-ink/30"
                >
                  {{ item.excerpt.content.length }} 字
                </span>
              </div>

              <div v-if="editingExcerptId === item.excerpt.id" class="mt-2 space-y-2">
                <textarea
                  :value="excerptNoteDraft"
                  rows="3"
                  class="w-full rounded border border-line bg-surface/70 px-2 py-1 text-sm outline-none focus:border-accent"
                  placeholder="写备注…"
                  @input="onExcerptNoteInput"
                ></textarea>
                <div class="flex justify-end gap-2">
                  <button
                    type="button"
                    class="rounded px-1.5 py-0.5 text-xs text-ink/45 transition hover:bg-surface-muted hover:text-ink disabled:opacity-40"
                    :disabled="excerptBusy"
                    @click="emit('cancelExcerptNote')"
                  >
                    取消
                  </button>
                  <Button
                    size="sm"
                    :disabled="excerptBusy"
                    @click="emit('saveExcerptNote', item.excerpt)"
                  >
                    保存备注
                  </Button>
                </div>
              </div>
            </li>
          </ul>

          <RouterLink
            to="/zhiwei"
            class="block text-center text-xs text-accent transition hover:underline"
          >
            查看全部摘录
          </RouterLink>
        </div>
      </template>

      <template v-else-if="tab === 'notes'">
        <p v-if="readerNoteError" class="mb-2 text-xs text-danger">{{ readerNoteError }}</p>
        <p v-if="readerNotes.length === 0" class="px-2 py-8 text-center text-sm text-ink/45">
          选中正文后点「笔记」，即可把想法锚定到原文。
        </p>
        <p v-else-if="filteredNoteCount === 0" class="px-2 py-8 text-center text-sm text-ink/45">
          没有匹配的笔记，换个词试试。
        </p>
        <div v-else class="space-y-4">
          <section v-for="group in visibleNoteGroups" :key="group.key">
            <h3 class="mb-1 px-1 text-[11px] tracking-wide text-ink/35">{{ group.label }}</h3>
            <ul class="space-y-2">
              <li
                v-for="note in group.notes"
                :key="note.id"
                class="rounded-md border border-line p-2 [content-visibility:auto] [contain-intrinsic-size:auto_160px]"
                :data-editing-card="editingReaderNoteId === note.id ? 'true' : undefined"
                :data-note-id="note.id"
              >
                <p
                  class="line-clamp-2 min-h-[40px] whitespace-pre-wrap break-words border-l-2 border-accent/40 pl-2 text-xs leading-5 text-ink/45"
                >
                  {{ note.quote }}
                </p>
                <p
                  class="mt-1.5 line-clamp-3 min-h-[72px] whitespace-pre-wrap break-words text-sm leading-6 text-ink/75"
                >
                  {{ note.content }}
                </p>
                <div class="mt-1.5 flex items-center gap-0.5">
                  <button
                    type="button"
                    class="flex h-6 w-6 items-center justify-center rounded text-accent transition hover:bg-accent/10"
                    title="查看全文"
                    aria-label="查看全文"
                    @click="openDetail('note', note.id)"
                  >
                    <ReaderIcon name="eye" class="h-3.5 w-3.5" />
                  </button>
                  <button
                    type="button"
                    class="flex h-6 w-6 items-center justify-center rounded text-ink/40 transition hover:bg-surface-muted hover:text-ink"
                    title="回到原文"
                    aria-label="回到原文"
                    @click="emit('selectReaderNote', note)"
                  >
                    <ReaderIcon name="arrow-left" class="h-3.5 w-3.5" />
                  </button>
                  <button
                    type="button"
                    class="flex h-6 w-6 items-center justify-center rounded text-ink/40 transition hover:bg-surface-muted hover:text-ink disabled:opacity-40"
                    title="编辑笔记"
                    aria-label="编辑笔记"
                    :disabled="readerNoteBusy"
                    @click="emit('editReaderNote', note)"
                  >
                    <ReaderIcon name="edit" class="h-3.5 w-3.5" />
                  </button>
                  <button
                    type="button"
                    class="flex h-6 w-6 items-center justify-center rounded text-ink/40 transition hover:bg-danger-soft hover:text-danger disabled:opacity-40"
                    title="删除笔记"
                    aria-label="删除笔记"
                    :disabled="readerNoteBusy"
                    @click="emit('deleteReaderNote', note)"
                  >
                    <ReaderIcon name="trash" class="h-3.5 w-3.5" />
                  </button>
                  <span
                    v-if="note.content.length > 120"
                    class="ml-auto text-[10px] tabular-nums text-ink/30"
                  >
                    {{ note.content.length }} 字
                  </span>
                </div>

                <div v-if="editingReaderNoteId === note.id" class="mt-2 space-y-2">
                  <textarea
                    :value="readerNoteDraft"
                    rows="3"
                    class="w-full rounded border border-line bg-surface/70 px-2 py-1 text-sm outline-none focus:border-accent"
                    placeholder="修改笔记…"
                    @input="onReaderNoteInput"
                  ></textarea>
                  <div class="flex justify-end gap-2">
                    <button
                      type="button"
                      class="rounded px-1.5 py-0.5 text-xs text-ink/45 transition hover:bg-surface-muted hover:text-ink disabled:opacity-40"
                      :disabled="readerNoteBusy"
                      @click="emit('cancelReaderNoteEdit')"
                    >
                      取消
                    </button>
                    <Button
                      size="sm"
                      :disabled="readerNoteBusy"
                      @click="emit('saveReaderNote', note)"
                    >
                      保存笔记
                    </Button>
                  </div>
                </div>
              </li>
            </ul>
          </section>
        </div>
      </template>

      <template v-else-if="tab === 'terms'">
        <div class="space-y-3">
          <p v-if="termError" class="text-xs text-danger">{{ termError }}</p>
          <div class="flex items-center justify-between gap-2">
            <button
              type="button"
              class="flex items-center gap-2 rounded-md border px-2 py-1.5 text-xs transition"
              :class="
                contentColorEnabled
                  ? 'border-accent/40 bg-accent/10 text-accent'
                  : 'border-line text-ink/50 hover:text-ink'
              "
              :disabled="termBusy"
              :aria-pressed="contentColorEnabled"
              @click="emit('toggleContentColor')"
            >
              <span
                class="h-2.5 w-2.5 rounded-full"
                :class="contentColorEnabled ? 'bg-accent' : 'bg-ink/20'"
              ></span>
              {{ contentColorEnabled ? '内容上色已开启' : '内容上色已关闭' }}
            </button>
            <button
              type="button"
              class="rounded-md bg-accent px-2.5 py-1 text-xs font-medium text-on-accent transition hover:opacity-90"
              :disabled="termBusy"
              @click="emit('createTermGroup')"
            >
              新建
            </button>
          </div>

          <input
            v-model="termQuery"
            type="search"
            placeholder="搜索高亮词…"
            aria-label="搜索高亮词"
            class="w-full rounded-md border border-line bg-surface/70 px-2.5 py-1.5 text-xs outline-none focus:border-accent"
          />

          <div class="flex items-center justify-between gap-2">
            <span class="text-[10px] text-ink/30">点击词条定位，编辑按钮改色</span>
            <div class="flex items-center gap-1">
              <button
                type="button"
                class="rounded px-1.5 py-0.5 text-[10px] text-ink/40 transition hover:bg-surface-muted hover:text-ink"
                :disabled="termBusy"
                @click="emit('importTermGroups')"
              >
                导入
              </button>
              <button
                type="button"
                class="rounded px-1.5 py-0.5 text-[10px] text-ink/40 transition hover:bg-surface-muted hover:text-ink"
                :disabled="termBusy"
                @click="emit('exportTermGroups')"
              >
                导出
              </button>
              <button
                type="button"
                class="rounded px-1.5 py-0.5 text-[10px] text-ink/40 transition hover:bg-surface-muted hover:text-ink"
                :disabled="termBusy"
                @click="emit('mergeTermGroups')"
              >
                合并同色
              </button>
            </div>
          </div>

          <p
            v-if="filteredTermGroups.length === 0"
            class="px-2 py-8 text-center text-sm text-ink/45"
          >
            {{ termQuery.trim() ? '没有匹配的高亮词。' : '还没有高亮词。' }}
          </p>
          <ul v-else class="space-y-1.5">
            <li
              v-for="group in filteredTermGroups"
              :key="group.id"
              class="flex items-start gap-2 rounded-md border border-line p-2"
            >
              <span
                class="mt-1 h-2.5 w-2.5 shrink-0 rounded-full"
                :style="{ backgroundColor: `var(${termColorVar(group.color)})` }"
              ></span>
              <button
                type="button"
                class="min-w-0 flex-1 text-left"
                @click="emit('selectTermGroup', group)"
              >
                <span class="block truncate text-sm text-ink/75">
                  {{ group.terms.slice(0, 3).join('、') }}
                  <span v-if="group.terms.length > 3" class="text-ink/40">
                    +{{ group.terms.length - 3 }}
                  </span>
                </span>
                <span class="mt-0.5 block text-[10px] text-ink/35">
                  {{ termScopeLabel(group) }} · {{ group.terms.length }} 个词
                </span>
              </button>
              <button
                type="button"
                class="flex h-6 w-6 shrink-0 items-center justify-center rounded text-ink/35 transition hover:bg-surface-muted hover:text-accent disabled:opacity-40"
                title="编辑高亮词"
                aria-label="编辑高亮词"
                :disabled="termBusy"
                @click="emit('editTermGroup', group)"
              >
                <ReaderIcon name="edit" class="h-3.5 w-3.5" />
              </button>
              <button
                type="button"
                class="flex h-6 w-6 shrink-0 items-center justify-center rounded text-ink/35 transition hover:bg-danger-soft hover:text-danger disabled:opacity-40"
                title="删除高亮词"
                aria-label="删除高亮词"
                :disabled="termBusy"
                @click="emit('deleteTermGroup', group)"
              >
                <ReaderIcon name="trash" class="h-3.5 w-3.5" />
              </button>
            </li>
          </ul>
        </div>
      </template>

      <template v-else>
        <p v-if="highlightError" class="mb-2 text-xs text-danger">{{ highlightError }}</p>
        <p v-if="totalHighlights === 0" class="px-2 py-8 text-center text-sm text-ink/45">
          选中正文文字即可添加高亮。
        </p>
        <p
          v-else-if="filteredHighlightCount === 0"
          class="px-2 py-8 text-center text-sm text-ink/45"
        >
          没有匹配的标注，换个词试试。
        </p>
        <div v-else class="space-y-4">
          <section v-for="group in visibleHighlightGroups" :key="group.key">
            <h3 class="mb-1 px-1 text-[11px] tracking-wide text-ink/35">{{ group.label }}</h3>
            <ul class="space-y-2">
              <li
                v-for="highlight in group.items"
                :key="highlight.id"
                class="rounded-md border border-line p-2 [content-visibility:auto] [contain-intrinsic-size:auto_124px]"
                :data-editing-card="editingHighlightId === highlight.id ? 'true' : undefined"
              >
                <div class="flex items-start justify-between gap-2">
                  <span class="flex items-center gap-1.5">
                    <span
                      class="h-2 w-2 shrink-0 rounded-full"
                      :style="{ backgroundColor: highlightHex(highlight.color) }"
                    ></span>
                    <span class="text-[11px] uppercase tracking-wide text-ink/35">
                      {{ highlight.color ?? 'yellow' }}
                    </span>
                  </span>
                </div>
                <p
                  class="mt-1 line-clamp-3 min-h-[72px] whitespace-pre-wrap break-words text-sm leading-6 text-ink/75"
                >
                  {{ highlight.selectedText }}
                </p>

                <div class="mt-1.5 flex items-center gap-0.5">
                  <button
                    type="button"
                    class="flex h-6 w-6 items-center justify-center rounded text-accent transition hover:bg-accent/10"
                    title="查看全文"
                    aria-label="查看全文"
                    @click="openDetail('highlight', highlight.id)"
                  >
                    <ReaderIcon name="eye" class="h-3.5 w-3.5" />
                  </button>
                  <button
                    type="button"
                    class="flex h-6 w-6 items-center justify-center rounded text-ink/40 transition hover:bg-surface-muted hover:text-ink"
                    title="回到原文"
                    aria-label="回到原文"
                    @click="emit('selectHighlight', highlight)"
                  >
                    <ReaderIcon name="arrow-left" class="h-3.5 w-3.5" />
                  </button>
                  <button
                    type="button"
                    class="flex h-6 w-6 items-center justify-center rounded text-ink/40 transition hover:bg-danger-soft hover:text-danger"
                    title="删除标注"
                    aria-label="删除标注"
                    @click="emit('deleteHighlight', highlight)"
                  >
                    <ReaderIcon name="trash" class="h-3.5 w-3.5" />
                  </button>
                  <span
                    v-if="highlight.selectedText.length > 120"
                    class="ml-auto text-[10px] tabular-nums text-ink/30"
                  >
                    {{ highlight.selectedText.length }} 字
                  </span>
                </div>

                <div v-if="editingHighlightId === highlight.id" class="mt-2 space-y-2">
                  <textarea
                    :value="annotationDraft"
                    rows="3"
                    class="w-full rounded border border-line bg-surface/70 px-2 py-1 text-sm outline-none focus:border-accent"
                    placeholder="写批注…"
                    @input="onAnnotationInput"
                  ></textarea>
                  <div class="flex items-center justify-between gap-2">
                    <div class="flex gap-1">
                      <button
                        v-for="color in highlightColors"
                        :key="color.name"
                        type="button"
                        class="h-5 w-5 rounded-full border"
                        :class="
                          highlight.color === color.name ? 'border-ink/50' : 'border-transparent'
                        "
                        :style="{ backgroundColor: color.hex }"
                        :title="color.name"
                        @click="emit('updateHighlightColor', highlight, color.name)"
                      ></button>
                    </div>
                    <div class="flex items-center gap-2">
                      <button
                        type="button"
                        class="rounded px-1.5 py-0.5 text-xs text-ink/45 transition hover:bg-surface-muted hover:text-ink disabled:opacity-40"
                        :disabled="highlightBusy"
                        @click="emit('cancelAnnotationEdit')"
                      >
                        取消
                      </button>
                      <Button
                        size="sm"
                        :disabled="highlightBusy || !annotationDraft.trim()"
                        @click="emit('saveAnnotation', highlight)"
                      >
                        保存批注
                      </Button>
                    </div>
                  </div>
                </div>
              </li>
            </ul>
          </section>
        </div>
      </template>

      <div
        v-if="!detailView && hasMore"
        class="mt-3 flex flex-col items-center gap-2"
        data-sidebar-more
      >
        <button
          type="button"
          class="rounded px-2 py-1 text-xs text-accent transition hover:bg-accent/10"
          @click="loadMore"
        >
          继续显示（已显示 {{ shownCount }} / {{ batchTotal }}）
        </button>
        <span ref="sentinelRef" class="block h-px w-full"></span>
      </div>
    </div>

    <footer
      class="flex items-center justify-between border-t border-line px-3 py-2 text-[11px] text-ink/35"
    >
      <span v-if="detailView">{{ detailView.content.length }} 字 · 全文</span>
      <span v-else>
        <template v-if="tab === 'toc'">共 {{ tocItems.length }} 章</template>
        <template v-else-if="tab === 'bookmarks'">共 {{ bookmarks.length }} 条书签</template>
        <template v-else-if="tab === 'excerpts'">共 {{ excerptItems.length }} 条摘录</template>
        <template v-else-if="tab === 'notes'">共 {{ readerNotes.length }} 条笔记</template>
        <template v-else-if="tab === 'terms'">共 {{ termGroups.length }} 个高亮词</template>
        <template v-else>共 {{ totalHighlights }} 条标注</template>
        <template v-if="listQuery.trim() && batchTotal !== 0"> · 筛出 {{ batchTotal }}</template>
        <template v-if="hasMore"> · 已显示 {{ shownCount }}</template>
      </span>
      <button
        v-if="detailView"
        type="button"
        class="text-accent transition hover:underline"
        @click="closeDetail"
      >
        返回列表
      </button>
      <button
        v-else-if="tab === 'toc' && tocItems.length > 0"
        type="button"
        class="text-accent transition hover:underline"
        @click="locateCurrent"
      >
        定位当前章节
      </button>
    </footer>

    <SidebarResizeHandle
      side="left"
      :width="sidebarWidth"
      :min="SIDEBAR_MIN_WIDTH"
      :max="SIDEBAR_MAX_WIDTH"
      label="调整阅读侧栏宽度"
      @start="onResizePointerDown"
      @nudge="onResizeNudge"
    />
  </aside>
</template>
