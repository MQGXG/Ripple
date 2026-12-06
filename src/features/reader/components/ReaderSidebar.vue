<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { RouterLink } from 'vue-router'
import Button from '@/components/ui/Button.vue'
import type { Bookmark, Excerpt, Highlight, HighlightAnnotation, ReaderNote, TermHighlight } from '@/types/app'
import type { ReaderTocItem } from '@/features/reader/services/readerAdapter'
import type {
  ReaderExcerptItem,
  ReaderNoteGroup,
  ReaderSidebarTab,
} from './readerSidebarTypes'
import { termColorVar } from '@/theme/termColors'

interface HighlightGroup {
  key: string
  label: string
  items: Highlight[]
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
  termNotice: string | null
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
}>()

const listRef = ref<HTMLElement | null>(null)
const termQuery = ref('')

const filteredTermGroups = computed(() => {
  const query = termQuery.value.trim().toLowerCase()

  if (!query) return props.termGroups

  return props.termGroups.filter((group) =>
    group.terms.some((term) => term.toLowerCase().includes(query)),
  )
})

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
</script>

<template>
  <aside class="absolute inset-y-0 left-0 z-20 flex w-80 flex-col border-r border-line bg-canvas">
    <header class="flex flex-wrap items-center gap-1 border-b border-line p-2">
      <button
        v-for="item in tabs"
        :key="item.id"
        type="button"
        class="rounded px-2 py-1.5 text-xs transition"
        :class="
          tab === item.id
            ? 'bg-accent/10 font-medium text-accent'
            : 'text-ink/55 hover:bg-surface-muted hover:text-ink'
        "
        @click="emit('update:tab', item.id)"
      >
        {{ item.label }}
        <span class="ml-1 tabular-nums text-ink/35">{{ item.count }}</span>
      </button>
      <button
        type="button"
        class="ml-auto rounded px-2 py-1 text-xs text-ink/40 transition hover:bg-surface-muted hover:text-ink"
        aria-label="关闭侧栏"
        @click="emit('close')"
      >
        ×
      </button>
    </header>

    <div ref="listRef" class="min-h-0 flex-1 overflow-y-auto p-3">
      <template v-if="tab === 'toc'">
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
              class="mt-1 shrink-0 rounded px-1 text-xs text-ink/35 transition hover:text-danger"
              @click="emit('deleteBookmark', bookmark)"
            >
              删除
            </button>
          </li>
        </ul>
      </template>

      <template v-else-if="tab === 'excerpts'">
        <p v-if="excerptError" class="mb-2 text-xs text-danger">{{ excerptError }}</p>
        <p v-if="excerptItems.length === 0" class="px-2 py-8 text-center text-sm text-ink/45">
          选中正文后点「摘录」，或到知微查看全部。
        </p>
        <div v-else class="space-y-3">
          <ul class="space-y-2">
            <li
              v-for="item in excerptItems"
              :key="item.excerpt.id"
              class="rounded-md border border-line p-2"
            >
              <div class="flex items-start gap-2">
                <button
                  type="button"
                  class="min-w-0 flex-1 text-left"
                  @click="emit('selectExcerpt', item.excerpt)"
                >
                  <span class="block text-[11px] tracking-wide text-ink/35">{{ item.label }}</span>
                  <span class="mt-1 block text-sm leading-6 text-ink/75">
                    {{ item.excerpt.content }}
                  </span>
                  <span
                    v-if="item.excerpt.note"
                    class="mt-1 block rounded bg-surface-muted/60 px-2 py-1 text-xs text-ink/55"
                  >
                    {{ item.excerpt.note }}
                  </span>
                  <span v-if="item.excerpt.tags.length > 0" class="mt-1 flex flex-wrap gap-1">
                    <span
                      v-for="tag in item.excerpt.tags"
                      :key="tag.id"
                      class="rounded-full border border-line px-1.5 py-0.5 text-[10px] text-ink/45"
                    >
                      {{ tag.name }}
                    </span>
                  </span>
                </button>
                <button
                  type="button"
                  class="shrink-0 rounded px-1 text-xs text-ink/35 transition hover:text-danger"
                  @click="emit('deleteExcerpt', item.excerpt)"
                >
                  删除
                </button>
              </div>

              <div v-if="editingExcerptId === item.excerpt.id" class="mt-2 space-y-2">
                <textarea
                  :value="excerptNoteDraft"
                  rows="3"
                  class="w-full rounded border border-line bg-surface/70 px-2 py-1 text-sm outline-none focus:border-accent"
                  placeholder="写备注…"
                  @input="onExcerptNoteInput"
                ></textarea>
                <div class="flex justify-end">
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
        <div v-else class="space-y-4">
          <section v-for="group in readerNoteGroups" :key="group.key">
            <h3 class="mb-1 px-1 text-[11px] tracking-wide text-ink/35">{{ group.label }}</h3>
            <ul class="space-y-2">
              <li
                v-for="note in group.notes"
                :key="note.id"
                class="rounded-md border border-line p-2"
              >
                <button
                  type="button"
                  class="w-full text-left"
                  @click="emit('selectReaderNote', note)"
                >
                  <span class="block border-l-2 border-accent/40 pl-2 text-xs leading-5 text-ink/45">
                    {{ note.quote }}
                  </span>
                  <span class="mt-1.5 block text-sm leading-6 text-ink/75">
                    {{ note.content }}
                  </span>
                </button>
                <div class="mt-1.5 flex justify-end gap-2">
                  <button
                    type="button"
                    class="rounded px-1.5 py-0.5 text-[10px] text-ink/40 transition hover:bg-surface-muted hover:text-ink"
                    :disabled="readerNoteBusy"
                    @click="emit('editReaderNote', note)"
                  >
                    编辑
                  </button>
                  <button
                    type="button"
                    class="rounded px-1.5 py-0.5 text-[10px] text-ink/40 transition hover:bg-danger-soft hover:text-danger disabled:opacity-40"
                    :disabled="readerNoteBusy"
                    @click="emit('deleteReaderNote', note)"
                  >
                    删除
                  </button>
                </div>

                <div v-if="editingReaderNoteId === note.id" class="mt-2 space-y-2">
                  <textarea
                    :value="readerNoteDraft"
                    rows="3"
                    class="w-full rounded border border-line bg-surface/70 px-2 py-1 text-sm outline-none focus:border-accent"
                    placeholder="修改笔记…"
                    @input="onReaderNoteInput"
                  ></textarea>
                  <div class="flex justify-end">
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
          <p v-if="termNotice" class="text-xs text-accent">{{ termNotice }}</p>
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
                class="shrink-0 rounded px-1 text-xs text-ink/35 transition hover:text-accent disabled:opacity-40"
                :disabled="termBusy"
                @click="emit('editTermGroup', group)"
              >
                编辑
              </button>
              <button
                type="button"
                class="shrink-0 rounded px-1 text-xs text-ink/35 transition hover:text-danger disabled:opacity-40"
                :disabled="termBusy"
                @click="emit('deleteTermGroup', group)"
              >
                删除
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
        <div v-else class="space-y-4">
          <section v-for="group in highlightGroups" :key="group.key">
            <h3 class="mb-1 px-1 text-[11px] tracking-wide text-ink/35">{{ group.label }}</h3>
            <ul class="space-y-2">
              <li
                v-for="highlight in group.items"
                :key="highlight.id"
                class="rounded-md border border-line p-2"
              >
                <div class="flex items-start gap-2">
                  <button
                    type="button"
                    class="min-w-0 flex-1 text-left"
                    @click="emit('selectHighlight', highlight)"
                  >
                    <span class="flex items-center gap-1.5">
                      <span
                        class="h-2 w-2 shrink-0 rounded-full"
                        :style="{ backgroundColor: highlightHex(highlight.color) }"
                      ></span>
                      <span class="text-[11px] uppercase tracking-wide text-ink/35">
                        {{ highlight.color ?? 'yellow' }}
                      </span>
                    </span>
                    <span class="mt-1 block text-sm leading-6 text-ink/75">
                      {{ highlight.selectedText }}
                    </span>
                  </button>
                  <button
                    type="button"
                    class="shrink-0 rounded px-1 text-xs text-ink/35 transition hover:text-danger"
                    @click="emit('deleteHighlight', highlight)"
                  >
                    删除
                  </button>
                </div>

                <div v-if="highlight.annotations.length" class="mt-2 space-y-1">
                  <p
                    v-for="annotation in highlight.annotations"
                    :key="annotation.id"
                    class="rounded bg-surface-muted/60 px-2 py-1 text-xs text-ink/60"
                  >
                    {{ annotation.content }}
                    <button
                      type="button"
                      class="ml-1 text-ink/30 transition hover:text-danger"
                      @click="emit('removeAnnotation', highlight, annotation)"
                    >
                      ×
                    </button>
                  </p>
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
                    <Button
                      size="sm"
                      :disabled="highlightBusy || !annotationDraft.trim()"
                      @click="emit('saveAnnotation', highlight)"
                    >
                      保存批注
                    </Button>
                  </div>
                </div>
              </li>
            </ul>
          </section>
        </div>
      </template>
    </div>

    <footer
      class="flex items-center justify-between border-t border-line px-3 py-2 text-[11px] text-ink/35"
    >
      <span>
        <template v-if="tab === 'toc'">共 {{ tocItems.length }} 章</template>
        <template v-else-if="tab === 'bookmarks'">共 {{ bookmarks.length }} 条书签</template>
        <template v-else-if="tab === 'excerpts'">共 {{ excerptItems.length }} 条摘录</template>
        <template v-else-if="tab === 'notes'">共 {{ readerNotes.length }} 条笔记</template>
        <template v-else-if="tab === 'terms'">共 {{ termGroups.length }} 个高亮词</template>
        <template v-else>共 {{ totalHighlights }} 条标注</template>
      </span>
      <button
        v-if="tab === 'toc' && tocItems.length > 0"
        type="button"
        class="text-accent transition hover:underline"
        @click="locateCurrent"
      >
        定位当前章节
      </button>
    </footer>
  </aside>
</template>
