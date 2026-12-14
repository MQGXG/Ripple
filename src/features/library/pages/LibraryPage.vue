<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { onFileDrop } from '@/platform/dragDrop'
import type { UnlistenFn } from '@/platform/events'
import { isOverFileDropZone } from '@/composables/useFileDropZone'
import { useScrollBatch } from '@/composables/useScrollBatch'
import { toIpcError } from '@/services/ipc/invoke'
import { deleteBook as deleteBookById, listBooks } from '@/features/library/services/books'
import { useBookImport } from '@/features/library/composables/useBookImport'
import {
  assignBookGroup,
  listBookGroups,
} from '@/features/library/services/bookGroups'
import BookDetailOverlay from '@/features/library/components/BookDetailOverlay.vue'
import BookGroupsDialog from '@/features/library/components/BookGroupsDialog.vue'
import BookTrashDialog from '@/features/library/components/BookTrashDialog.vue'
import LibraryBookCard from '@/features/library/components/LibraryBookCard.vue'
import LibraryBookRow from '@/features/library/components/LibraryBookRow.vue'
import Button from '@/components/ui/Button.vue'
import EmptyState from '@/components/ui/EmptyState.vue'
import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import PageHeader from '@/components/ui/PageHeader.vue'
import type { BookGroup, BookSummary } from '@/types/app'

type LibraryView = 'grid' | 'list'
type LibrarySort = 'updatedDesc' | 'updatedAsc' | 'createdDesc' | 'title' | 'sizeDesc'

const VIEW_KEY = 'ripple.library.view'
const SORT_KEY = 'ripple.library.sort'
const ACTIVE_GROUP_KEY = 'ripple.library.group'
const SUPPORTED_EXTENSIONS = new Set(['epub', 'pdf', 'txt', 'md', 'docx'])

const router = useRouter()
const books = ref<BookSummary[]>([])
const groups = ref<BookGroup[]>([])
const ungroupedCount = ref(0)
const loading = ref(false)
const loadError = ref<string | null>(null)
const view = ref<LibraryView>(loadView())
const sort = ref<LibrarySort>(loadSort())
const activeGroup = ref(loadActiveGroup())
const search = ref('')
const detailId = ref<string | null>(null)
const groupsOpen = ref(false)
const trashOpen = ref(false)
const dragActive = ref(false)
const menuBookId = ref<string | null>(null)
const menuX = ref(0)
const menuY = ref(0)
const movePickerOpen = ref(false)
const deleteBusy = ref(false)
let dragUnlisten: UnlistenFn | null = null

const { importing, importStage, error: importError, importBook, importPaths } =
  useBookImport(loadAll)

function loadView(): LibraryView {
  try {
    return localStorage.getItem(VIEW_KEY) === 'list' ? 'list' : 'grid'
  } catch {
    return 'grid'
  }
}

function loadSort(): LibrarySort {
  const stored = localStorage.getItem(SORT_KEY)
  const allowed: LibrarySort[] = [
    'updatedDesc',
    'updatedAsc',
    'createdDesc',
    'title',
    'sizeDesc',
  ]

  return allowed.includes(stored as LibrarySort) ? (stored as LibrarySort) : 'updatedDesc'
}

function loadActiveGroup(): string {
  try {
    return localStorage.getItem(ACTIVE_GROUP_KEY) || 'all'
  } catch {
    return 'all'
  }
}

function persist(key: string, value: string) {
  try {
    localStorage.setItem(key, value)
  } catch {
    // 偏好写入失败不阻断书库。
  }
}

async function loadAll() {
  loading.value = true
  loadError.value = null

  try {
    const [loadedBooks, rawGroups] = await Promise.all([
      listBooks(),
      listBookGroups(),
    ])

    books.value = loadedBooks
    groups.value = rawGroups.groups
    ungroupedCount.value = rawGroups.ungroupedCount

    if (
      activeGroup.value !== 'all' &&
      activeGroup.value !== 'ungrouped' &&
      !groups.value.some((group) => group.id === activeGroup.value)
    ) {
      activeGroup.value = 'all'
    }
  } catch (cause) {
    loadError.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

const groupMap = computed(
  () => new Map(groups.value.map((group) => [group.id, group] as const)),
)

function groupNameFor(groupId: string | null): string {
  if (!groupId) return '未分组'
  return groupMap.value.get(groupId)?.name ?? '未分组'
}

function groupNameForBook(book: BookSummary): string {
  return groupNameFor(book.groupId)
}

const filteredBooks = computed(() => {
  const keyword = search.value.trim().toLowerCase()
  let result = books.value

  if (activeGroup.value === 'ungrouped') {
    result = result.filter((book) => !book.groupId)
  } else if (activeGroup.value !== 'all') {
    result = result.filter((book) => book.groupId === activeGroup.value)
  }

  if (keyword) {
    result = result.filter((book) => {
      const haystack = `${book.title} ${book.authors.join(' ')}`.toLowerCase()
      return haystack.includes(keyword)
    })
  }

  const sorted = [...result]

  switch (sort.value) {
    case 'updatedAsc':
      sorted.sort((a, b) => a.updatedAt.localeCompare(b.updatedAt))
      break
    case 'createdDesc':
      sorted.sort((a, b) => b.createdAt.localeCompare(a.createdAt))
      break
    case 'title':
      sorted.sort((a, b) => a.title.localeCompare(b.title, 'zh-CN'))
      break
    case 'sizeDesc':
      sorted.sort((a, b) => b.fileSize - a.fileSize)
      break
    default:
      sorted.sort((a, b) => b.updatedAt.localeCompare(a.updatedAt))
  }

  return sorted
})

const ungroupedBooksCount = computed(
  () => books.value.filter((book) => !book.groupId).length,
)

const batchSentinel = ref<HTMLElement | null>(null)

const { shownCount, hasMore, loadMore } = useScrollBatch({
  total: () => filteredBooks.value.length,
  resetKey: () => `${activeGroup.value}|${search.value}|${sort.value}|${view.value}`,
  sentinel: batchSentinel,
})

const visibleBooks = computed(() => filteredBooks.value.slice(0, shownCount.value))

function selectGroup(id: string) {
  activeGroup.value = id
  persist(ACTIVE_GROUP_KEY, id)
}

function setView(next: LibraryView) {
  view.value = next
  persist(VIEW_KEY, next)
}

function openDetail(id: string) {
  detailId.value = id
}

function readBook(id: string) {
  void router.push({ name: 'reader', params: { id } })
}

function openMenu(book: BookSummary, event: MouseEvent) {
  menuBookId.value = book.id
  movePickerOpen.value = false
  menuX.value = Math.min(event.clientX, window.innerWidth - 220)
  menuY.value = Math.min(event.clientY, window.innerHeight - 280)
}

function closeMenu() {
  menuBookId.value = null
  movePickerOpen.value = false
}

async function moveBook(groupId: string | null) {
  const bookId = menuBookId.value

  if (!bookId) return

  try {
    await assignBookGroup(bookId, groupId)
    closeMenu()
    await loadAll()
  } catch (cause) {
    loadError.value = toIpcError(cause).message
    closeMenu()
  }
}

async function deleteBook() {
  const bookId = menuBookId.value

  if (!bookId || deleteBusy.value) return

  const book = books.value.find((item) => item.id === bookId)

  if (!book || !window.confirm(`将《${book.title}》移入回收站？可随时恢复。`)) return

  deleteBusy.value = true

  try {
    await deleteBookById(bookId)
    closeMenu()
    await loadAll()
  } catch (cause) {
    loadError.value = toIpcError(cause).message
  } finally {
    deleteBusy.value = false
  }
}

function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path
}

function isSupportedFile(path: string): boolean {
  const extension = fileName(path).split('.').pop()?.toLowerCase() ?? ''
  return SUPPORTED_EXTENSIONS.has(extension)
}

async function setupDragDrop() {
  dragUnlisten = await onFileDrop((event) => {
    if (event.type === 'enter' || event.type === 'over') {
      // 指针位于封面等局部拖放区时，不显示整页“拖放导入书籍”遮罩。
      dragActive.value = event.position ? !isOverFileDropZone(event.position) : true
      return
    }

    if (event.type === 'leave') {
      dragActive.value = false
      return
    }

    if (event.type === 'drop') {
      dragActive.value = false

      // 落在局部拖放区的文件由该区域自行处理，交给书库导入会重复响应。
      if (event.position && isOverFileDropZone(event.position)) return

      const paths = event.paths.filter(isSupportedFile)

      if (paths.length > 0) void importPaths(paths)
    }
  })
}

watch(view, (value) => persist(VIEW_KEY, value))
watch(sort, (value) => persist(SORT_KEY, value))

onMounted(() => {
  void loadAll()
  void setupDragDrop()
})

onUnmounted(() => {
  dragUnlisten?.()
  dragUnlisten = null
})
</script>

<template>
  <section class="flex min-h-full flex-1 flex-col px-6 py-6 lg:px-10 lg:py-8">
    <PageHeader
      title="书库"
      description="所有导入的书籍都在这里。分组、切换视图，或直接把文件拖进来。"
    >
      <template #actions>
        <Button variant="secondary" @click="trashOpen = true">回收站</Button>
        <Button :disabled="importing" @click="importBook">
          {{ importing ? '导入中…' : '导入书籍' }}
        </Button>
      </template>
      <template #meta>
        <p v-if="importStage" class="mt-2 text-sm text-accent">{{ importStage }}</p>
      </template>
    </PageHeader>

    <ErrorBanner :message="loadError ?? importError" />

    <div class="mb-4 flex flex-wrap items-center gap-2">
      <div class="relative min-w-0 flex-1 sm:max-w-md">
        <svg
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="1.8"
          class="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-ink/30"
        >
          <circle cx="11" cy="11" r="7" />
          <path d="m16.5 16.5 4 4" />
        </svg>
        <input
          v-model="search"
          type="search"
          class="w-full rounded-lg border border-line bg-canvas py-2 pl-9 pr-3 text-sm outline-none transition placeholder:text-ink/30 focus:border-accent"
          placeholder="搜索书名、作者"
        />
      </div>

      <div class="flex items-center gap-1 rounded-lg border border-line bg-canvas p-1">
        <button
          type="button"
          class="flex h-7 w-7 items-center justify-center rounded-md transition"
          :class="view === 'grid' ? 'bg-accent text-on-accent' : 'text-ink/45 hover:bg-surface-muted'"
          aria-label="网格视图"
          @click="setView('grid')"
        >
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" class="h-4 w-4">
            <rect x="4" y="4" width="6" height="6" rx="1" />
            <rect x="14" y="4" width="6" height="6" rx="1" />
            <rect x="4" y="14" width="6" height="6" rx="1" />
            <rect x="14" y="14" width="6" height="6" rx="1" />
          </svg>
        </button>
        <button
          type="button"
          class="flex h-7 w-7 items-center justify-center rounded-md transition"
          :class="view === 'list' ? 'bg-accent text-on-accent' : 'text-ink/45 hover:bg-surface-muted'"
          aria-label="列表视图"
          @click="setView('list')"
        >
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" class="h-4 w-4">
            <path d="M4 6h16M4 12h16M4 18h16" />
          </svg>
        </button>
      </div>

      <select
        v-model="sort"
        class="rounded-lg border border-line bg-canvas px-3 py-2 text-xs text-ink/60 outline-none focus:border-accent"
        aria-label="排序"
      >
        <option value="updatedDesc">最近更新</option>
        <option value="updatedAsc">最早更新</option>
        <option value="createdDesc">最新创建</option>
        <option value="title">书名顺序</option>
        <option value="sizeDesc">文件最大</option>
      </select>
    </div>

    <div class="mb-5 flex flex-wrap items-center gap-2 rounded-xl border border-line bg-canvas p-2">
      <button
        type="button"
        class="rounded-full px-3 py-1.5 text-xs transition"
        :class="
          activeGroup === 'all'
            ? 'bg-accent text-on-accent'
            : 'text-ink/55 hover:bg-surface-muted'
        "
        @click="selectGroup('all')"
      >
        全部书籍 <span class="opacity-60">{{ books.length }}</span>
      </button>
      <button
        type="button"
        class="rounded-full px-3 py-1.5 text-xs transition"
        :class="
          activeGroup === 'ungrouped'
            ? 'bg-accent text-on-accent'
            : 'text-ink/55 hover:bg-surface-muted'
        "
        @click="selectGroup('ungrouped')"
      >
        未分组 <span class="opacity-60">{{ ungroupedBooksCount || ungroupedCount }}</span>
      </button>
      <button
        v-for="group in groups"
        :key="group.id"
        type="button"
        class="rounded-full px-3 py-1.5 text-xs transition"
        :class="
          activeGroup === group.id
            ? 'bg-accent text-on-accent'
            : 'text-ink/55 hover:bg-surface-muted'
        "
        @click="selectGroup(group.id)"
      >
        {{ group.name }} <span class="opacity-60">{{ group.bookCount }}</span>
      </button>

      <button
        type="button"
        class="rounded-full border border-dashed border-line px-3 py-1.5 text-xs text-ink/45 transition hover:border-accent/40 hover:text-accent"
        @click="groupsOpen = true"
      >
        + 新建分组
      </button>

      <div class="ml-auto flex items-center gap-1">
        <button
          type="button"
          class="rounded-full px-3 py-1.5 text-xs text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          @click="groupsOpen = true"
        >
          管理分组
        </button>
      </div>
    </div>

    <p v-if="loading" class="py-16 text-center text-sm text-ink/45">读取中…</p>
    <EmptyState
      v-else-if="books.length === 0"
      title="这里还很空。导入第一本书，澜自会起。"
    />
    <EmptyState
      v-else-if="filteredBooks.length === 0"
      title="没有匹配的书籍。换个关键词或分组看看。"
    />

    <div v-else-if="view === 'grid'" class="grid gap-4 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5">
      <LibraryBookCard
        v-for="book in visibleBooks"
        :key="book.id"
        :book="book"
        :group-name="groupNameForBook(book)"
        @open="openDetail(book.id)"
        @read="readBook(book.id)"
        @menu="openMenu(book, $event)"
      />

      <button
        type="button"
        class="flex min-h-52 flex-col items-center justify-center gap-2 rounded-xl border border-dashed border-line text-ink/35 transition hover:border-accent/40 hover:bg-surface-muted/40 hover:text-accent"
        :disabled="importing"
        @click="importBook"
      >
        <span class="text-3xl leading-none">+</span>
        <span class="text-xs">{{ importing ? '导入中…' : '导入书籍' }}</span>
      </button>
    </div>

    <div v-else class="space-y-2">
      <LibraryBookRow
        v-for="book in visibleBooks"
        :key="book.id"
        :book="book"
        :group-name="groupNameForBook(book)"
        @open="openDetail(book.id)"
        @read="readBook(book.id)"
        @menu="openMenu(book, $event)"
      />

      <button
        type="button"
        class="flex w-full items-center justify-center gap-2 rounded-xl border border-dashed border-line py-4 text-xs text-ink/35 transition hover:border-accent/40 hover:bg-surface-muted/40 hover:text-accent"
        :disabled="importing"
        @click="importBook"
      >
        <span class="text-lg leading-none">+</span>
        {{ importing ? '导入中…' : '导入书籍' }}
      </button>
    </div>

    <div v-if="!loading && hasMore" ref="batchSentinel" class="mt-6 flex justify-center">
      <button
        type="button"
        class="rounded-full border border-line bg-surface px-4 py-1.5 text-xs text-ink/45 transition hover:border-accent/40 hover:text-accent"
        @click="loadMore"
      >
        加载更多（{{ shownCount }} / {{ filteredBooks.length }}）
      </button>
    </div>

    <Teleport to="body">
      <BookDetailOverlay
        v-if="detailId"
        :book-id="detailId"
        :group-name="groupNameFor(books.find((book) => book.id === detailId)?.groupId ?? null)"
        @close="detailId = null"
        @deleted="loadAll"
        @changed="loadAll"
      />

      <BookGroupsDialog
        v-if="groupsOpen"
        :groups="groups"
        @close="groupsOpen = false"
        @changed="loadAll"
      />

      <BookTrashDialog
        :open="trashOpen"
        @close="trashOpen = false"
        @changed="loadAll"
      />

      <div v-if="menuBookId" class="fixed inset-0 z-40" @click="closeMenu"></div>
      <div
        v-if="menuBookId"
        class="fixed z-50 w-52 rounded-xl border border-line bg-canvas p-1 shadow-2xl"
        :style="{ left: `${menuX}px`, top: `${menuY}px` }"
        role="menu"
      >
        <button
          type="button"
          class="block w-full rounded-lg px-3 py-2 text-left text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="readBook(menuBookId); closeMenu()"
        >
          阅读
        </button>
        <button
          type="button"
          class="block w-full rounded-lg px-3 py-2 text-left text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="openDetail(menuBookId); closeMenu()"
        >
          书籍详情
        </button>
        <button
          type="button"
          class="block w-full rounded-lg px-3 py-2 text-left text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="movePickerOpen = !movePickerOpen"
        >
          移动到分组
        </button>
        <div v-if="movePickerOpen" class="my-1 border-t border-line pt-1">
          <button
            type="button"
            class="block w-full rounded-lg px-4 py-1.5 text-left text-xs text-ink/55 transition hover:bg-surface-muted hover:text-ink"
            @click="moveBook(null)"
          >
            未分组
          </button>
          <button
            v-for="group in groups"
            :key="group.id"
            type="button"
            class="block w-full rounded-lg px-4 py-1.5 text-left text-xs text-ink/55 transition hover:bg-surface-muted hover:text-ink"
            @click="moveBook(group.id)"
          >
            {{ group.name }}
          </button>
        </div>
        <button
          type="button"
          class="mt-1 block w-full rounded-lg px-3 py-2 text-left text-xs text-danger transition hover:bg-danger-soft"
          :disabled="deleteBusy"
          @click="deleteBook"
        >
          删除
        </button>
      </div>

      <div
        v-if="dragActive"
        class="pointer-events-none fixed inset-0 z-80 flex items-center justify-center bg-canvas/40 backdrop-blur-[2px]"
      >
        <div
          class="absolute inset-6 rounded-2xl border-2 border-dashed border-accent/60"
          aria-hidden="true"
        ></div>
        <div class="rounded-xl border border-line bg-canvas px-6 py-5 text-center shadow-xl">
          <p class="text-sm font-medium text-ink">拖放导入书籍</p>
          <p class="mt-1 text-xs text-ink/45">支持 EPUB / PDF / TXT / Markdown / Word（.docx）</p>
        </div>
      </div>
    </Teleport>
  </section>
</template>
