<script setup lang="ts">
import { computed, ref, watch } from 'vue'

import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import type { MergeChapterExportFormat } from '@/features/writer/services/chapterMergeExport'
import type { DocumentFolder, DocumentTreeItem } from '@/types/app'

interface ChapterGroup {
  id: string
  name: string
  items: DocumentTreeItem[]
}

const props = defineProps<{
  open: boolean
  workTitle: string
  chapters: DocumentTreeItem[]
  folders: DocumentFolder[]
  initialSelectedIds: string[]
  saving: boolean
  error: string | null
}>()

const emit = defineEmits<{
  close: []
  submit: [payload: { ids: string[]; format: MergeChapterExportFormat; filename: string }]
}>()

const selected = ref<string[]>([])
const format = ref<MergeChapterExportFormat>('txt')
const filename = ref('')

watch(
  () => props.open,
  (open) => {
    if (!open) return

    selected.value = [...props.initialSelectedIds]
    format.value = 'txt'
    filename.value = `${props.workTitle}-合并导出`
  },
  { immediate: true },
)

const selectedSet = computed(() => new Set(selected.value))
const groups = computed(() => buildGroups(props.chapters, props.folders))
const canSubmit = computed(
  () => selected.value.length > 0 && filename.value.trim().length > 0 && !props.saving,
)

function buildGroups(chapters: DocumentTreeItem[], folders: DocumentFolder[]): ChapterGroup[] {
  const folderMap = new Map(folders.map((folder) => [folder.id, folder]))
  const groups = new Map<string, ChapterGroup>()

  for (const chapter of chapters) {
    const id = chapter.folderId ?? '__ungrouped__'
    let group = groups.get(id)

    if (!group) {
      group = {
        id,
        name: chapter.folderId ? (folderMap.get(chapter.folderId)?.name ?? '未命名分卷') : '未分组',
        items: [],
      }
      groups.set(id, group)
    }

    group.items.push(chapter)
  }

  return [...groups.values()]
}

function groupSelected(group: ChapterGroup): boolean {
  return group.items.every((item) => selectedSet.value.has(item.id))
}

function toggle(id: string) {
  if (selectedSet.value.has(id)) {
    selected.value = selected.value.filter((item) => item !== id)
    return
  }

  selected.value = [...selected.value, id]
}

function toggleGroup(group: ChapterGroup) {
  const groupIds = new Set(group.items.map((item) => item.id))

  if (groupSelected(group)) {
    selected.value = selected.value.filter((id) => !groupIds.has(id))
    return
  }

  const next = new Set(selected.value)
  for (const id of groupIds) next.add(id)
  selected.value = [...next]
}

function selectAll() {
  selected.value = props.chapters.map((chapter) => chapter.id)
}

function clearAll() {
  selected.value = []
}

function submit() {
  if (!canSubmit.value) return

  const ids = props.chapters
    .filter((chapter) => selectedSet.value.has(chapter.id))
    .map((chapter) => chapter.id)

  emit('submit', {
    ids,
    format: format.value,
    filename: filename.value.trim(),
  })
}
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-[60] flex items-center justify-center bg-canvas/70 px-6 backdrop-blur-sm"
    @click.self="emit('close')"
  >
    <section
      class="flex max-h-[min(780px,calc(100vh-64px))] w-[min(860px,calc(100vw-48px))] flex-col overflow-hidden rounded-lg border border-line bg-surface shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-label="合并导出章节"
    >
      <header class="flex items-center justify-between border-b border-line px-5 py-3">
        <h2 class="text-base font-semibold text-ink">合并导出章节</h2>
        <button
          type="button"
          class="rounded px-2 text-xl leading-none text-ink/40 transition hover:bg-surface-muted hover:text-ink"
          title="关闭"
          @click="emit('close')"
        >
          ×
        </button>
      </header>

      <div class="min-h-0 flex-1 space-y-4 overflow-y-auto px-5 py-4">
        <section class="rounded-lg border border-line p-4">
          <div class="flex items-start justify-between gap-3">
            <div>
              <h3 class="text-sm font-medium text-ink">选择章节</h3>
              <p class="mt-1 text-xs text-ink/45">当前作品：{{ workTitle }}</p>
            </div>
            <div class="flex shrink-0 gap-2">
              <button
                type="button"
                class="rounded border border-line px-3 py-1 text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
                @click="selectAll"
              >
                全选
              </button>
              <button
                type="button"
                class="rounded border border-line px-3 py-1 text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
                @click="clearAll"
              >
                清空
              </button>
            </div>
          </div>

          <div class="mt-3 max-h-80 overflow-y-auto rounded border border-line">
            <div v-if="groups.length === 0" class="px-4 py-6 text-center text-xs text-ink/40">
              这个作品还没有可导出的章节。
            </div>
            <div v-for="group in groups" v-else :key="group.id">
              <label
                class="flex cursor-pointer items-center gap-2 border-b border-line bg-surface-muted px-3 py-2 text-xs font-medium text-ink/70"
              >
                <input
                  type="checkbox"
                  class="accent-[var(--ripple-accent)]"
                  :checked="groupSelected(group)"
                  @change="toggleGroup(group)"
                />
                <span class="min-w-0 flex-1 truncate">{{ group.name }}</span>
                <span class="text-[11px] text-ink/40">{{ group.items.length }} 章</span>
              </label>

              <label
                v-for="chapter in group.items"
                :key="chapter.id"
                class="flex cursor-pointer items-center gap-2 border-b border-line px-3 py-1.5 pl-8 text-xs text-ink/70 last:border-b-0 hover:bg-surface-muted"
              >
                <input
                  type="checkbox"
                  class="accent-[var(--ripple-accent)]"
                  :checked="selectedSet.has(chapter.id)"
                  @change="toggle(chapter.id)"
                />
                <span class="min-w-0 flex-1 truncate">{{ chapter.title }}</span>
                <span class="shrink-0 text-[11px] text-ink/40">{{ chapter.wordCount }} 字</span>
              </label>
            </div>
          </div>
        </section>

        <section class="rounded-lg border border-line p-4">
          <h3 class="text-sm font-medium text-ink">导出格式</h3>
          <div class="mt-2 grid gap-2 sm:grid-cols-3">
            <button
              type="button"
              class="rounded border px-3 py-2 text-left transition"
              :class="
                format === 'txt'
                  ? 'border-accent bg-accent/5'
                  : 'border-line hover:border-accent/50'
              "
              @click="format = 'txt'"
            >
              <span class="block text-sm font-medium text-ink">TXT</span>
              <span class="mt-0.5 block text-[11px] leading-4 text-ink/45">
                纯文本，按目录顺序合并
              </span>
            </button>
            <button
              type="button"
              class="rounded border px-3 py-2 text-left transition"
              :class="
                format === 'md' ? 'border-accent bg-accent/5' : 'border-line hover:border-accent/50'
              "
              @click="format = 'md'"
            >
              <span class="block text-sm font-medium text-ink">Markdown</span>
              <span class="mt-0.5 block text-[11px] leading-4 text-ink/45">
                保留标题、列表与基础格式
              </span>
            </button>
            <button
              type="button"
              class="rounded border px-3 py-2 text-left transition"
              :class="
                format === 'docx'
                  ? 'border-accent bg-accent/5'
                  : 'border-line hover:border-accent/50'
              "
              @click="format = 'docx'"
            >
              <span class="block text-sm font-medium text-ink">Word (.docx)</span>
              <span class="mt-0.5 block text-[11px] leading-4 text-ink/45">
                适合投稿与办公，保留分卷 / 章节标题、表格与图片
              </span>
            </button>
          </div>

          <label class="mt-3 block">
            <span class="text-xs text-ink/50">文件名</span>
            <span
              class="mt-1 flex items-center gap-2 rounded border border-line bg-canvas px-3 py-1.5"
            >
              <input
                v-model="filename"
                type="text"
                class="min-w-0 flex-1 bg-transparent text-sm text-ink outline-none"
                maxlength="200"
                @keydown.enter.prevent="submit"
              />
              <span class="shrink-0 text-xs text-ink/40">.{{ format }}</span>
            </span>
          </label>

          <p class="mt-2 text-[11px] leading-relaxed text-ink/40">
            多章将按目录顺序合并为一个文件；只选一章时也会带上章节标题导出。
          </p>
        </section>

        <ErrorBanner v-if="error" :message="error" />
      </div>

      <footer class="flex items-center justify-between gap-3 border-t border-line px-5 py-3">
        <span class="text-xs text-ink/45">已选 {{ selected.length }} 章</span>
        <div class="flex gap-2">
          <button
            type="button"
            class="rounded border border-line px-4 py-1.5 text-sm text-ink/60 transition hover:bg-surface-muted hover:text-ink"
            :disabled="saving"
            @click="emit('close')"
          >
            取消
          </button>
          <button
            type="button"
            class="rounded bg-accent px-4 py-1.5 text-sm font-medium text-on-accent transition hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
            :disabled="!canSubmit"
            @click="submit"
          >
            {{ saving ? '导出中…' : '开始导出' }}
          </button>
        </div>
      </footer>
    </section>
  </div>
</template>
