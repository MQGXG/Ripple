<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'

import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import ChapterReplayPanel from '@/features/writer/components/ChapterReplayPanel.vue'
import HistorySettingsDialog from '@/features/writer/components/HistorySettingsDialog.vue'
import { diffText } from '@/features/writer/services/textDiff'
import type { DocumentVersionDetail, DocumentVersionSummary } from '@/types/app'

const props = defineProps<{
  open: boolean
  documentId: string | null
  versions: DocumentVersionSummary[]
  loading: boolean
  selectedVersion: DocumentVersionSummary | null
  detail: DocumentVersionDetail | null
  detailLoading: boolean
  currentText: string
  restoring: boolean
  error: string | null
}>()

const emit = defineEmits<{
  close: []
  refresh: []
  create: []
  select: [version: DocumentVersionSummary]
  restore: [version: DocumentVersionSummary]
}>()

const compare = ref(false)
const settingsOpen = ref(false)
const tab = ref<'backup' | 'replay'>('backup')

const diff = computed(() =>
  props.detail ? diffText(props.currentText, props.detail.contentText) : null,
)

watch(
  () => props.open,
  (open) => {
    if (open) {
      compare.value = false
      tab.value = 'backup'
      window.addEventListener('keydown', onKeydown)
    } else {
      settingsOpen.value = false
      window.removeEventListener('keydown', onKeydown)
    }
  },
  { immediate: true },
)

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKeydown)
})

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape' && props.open && !settingsOpen.value) {
    event.preventDefault()
    emit('close')
  }
}

function formatTime(value: string): string {
  const date = new Date(value)
  return Number.isNaN(date.getTime())
    ? value
    : date.toLocaleString('zh-CN', {
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
      })
}

function versionLabel(version: DocumentVersionSummary): string {
  return version.isAuto ? '自动快照' : (version.changeSummary ?? '手动快照')
}

function handleSelect(version: DocumentVersionSummary) {
  emit('select', version)
}

function handleRestore(version: DocumentVersionSummary) {
  emit('restore', version)
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-50 flex items-center justify-center bg-canvas/70 px-6 backdrop-blur-sm"
      @click.self="emit('close')"
    >
      <section
        class="flex h-[min(760px,calc(100vh-64px))] w-[min(1100px,calc(100vw-48px))] flex-col overflow-hidden rounded-lg border border-line bg-surface shadow-xl"
        role="dialog"
        aria-modal="true"
        aria-label="章节历史"
      >
        <header class="flex items-center justify-between border-b border-line px-5 py-3">
          <div class="flex items-center gap-6">
            <h2 class="text-base font-semibold text-ink">章节历史</h2>
            <div class="flex items-center gap-1 text-xs">
              <button
                type="button"
                class="rounded px-2 py-1 transition"
                :class="
                  tab === 'backup'
                    ? 'bg-surface-muted font-medium text-ink'
                    : 'text-ink/50 hover:bg-surface-muted hover:text-ink'
                "
                @click="tab = 'backup'"
              >
                历史备份
              </button>
              <button
                type="button"
                class="rounded px-2 py-1 transition"
                :class="
                  tab === 'replay'
                    ? 'bg-surface-muted font-medium text-ink'
                    : 'text-ink/50 hover:bg-surface-muted hover:text-ink'
                "
                @click="tab = 'replay'"
              >
                写作回放
              </button>
            </div>
          </div>
          <div class="flex items-center gap-2">
            <button
              type="button"
              class="rounded px-2 py-1 text-xs text-ink/50 transition hover:bg-surface-muted hover:text-ink"
              :disabled="loading"
              @click="emit('refresh')"
            >
              刷新
            </button>
            <button
              type="button"
              class="rounded px-2 py-1 text-xs text-ink/50 transition hover:bg-surface-muted hover:text-ink"
              title="历史设置"
              @click="settingsOpen = true"
            >
              设置
            </button>
            <button
              type="button"
              class="rounded border border-line px-2 py-1 text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
              @click="emit('create')"
            >
              手动快照
            </button>
            <button
              type="button"
              class="rounded px-2 text-xl leading-none text-ink/40 transition hover:bg-surface-muted hover:text-ink"
              title="关闭"
              @click="emit('close')"
            >
              ×
            </button>
          </div>
        </header>

        <div v-if="tab === 'backup'" class="grid min-h-0 flex-1 grid-cols-[220px_1fr]">
          <aside class="min-h-0 overflow-y-auto border-r border-line">
            <div v-if="loading" class="px-4 py-6 text-xs text-ink/40">正在加载版本…</div>
            <div v-else-if="versions.length === 0" class="px-4 py-6 text-xs text-ink/40">
              还没有版本记录。
            </div>
            <ul v-else class="divide-y divide-line">
              <li v-for="version in versions" :key="version.id">
                <button
                  type="button"
                  class="block w-full px-4 py-3 text-left transition"
                  :class="
                    selectedVersion?.id === version.id
                      ? 'bg-surface-muted text-ink'
                      : 'text-ink/70 hover:bg-surface-muted'
                  "
                  @click="emit('select', version)"
                >
                  <div class="flex items-center justify-between gap-2">
                    <span class="text-xs font-medium">v{{ version.versionNumber }}</span>
                    <span
                      v-if="version.isAuto"
                      class="rounded bg-surface px-1 py-0.5 text-[10px] text-ink/45"
                    >
                      自动
                    </span>
                  </div>
                  <div class="mt-1 text-[11px] text-ink/40">
                    {{ formatTime(version.createdAt) }}
                  </div>
                  <p
                    v-if="version.preview"
                    class="mt-1 line-clamp-2 text-[11px] leading-relaxed text-ink/50"
                  >
                    {{ version.preview }}
                  </p>
                </button>
              </li>
            </ul>
          </aside>

          <div class="flex min-h-0 flex-col">
            <div
              class="flex flex-wrap items-start justify-between gap-3 border-b border-line px-6 py-4"
            >
              <div v-if="selectedVersion">
                <p class="text-sm font-medium text-ink">
                  {{ versionLabel(selectedVersion) }}
                  <span class="ml-2 text-xs font-normal text-ink/40">
                    v{{ selectedVersion.versionNumber }}
                  </span>
                </p>
                <p class="mt-1 text-xs text-ink/45">
                  {{ formatTime(selectedVersion.createdAt) }}
                  <span v-if="detail"> · {{ detail.wordCount }} 字</span>
                </p>
              </div>
              <button
                type="button"
                class="rounded bg-accent px-3 py-1.5 text-xs font-medium text-on-accent transition hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
                :disabled="!selectedVersion || restoring"
                @click="selectedVersion && emit('restore', selectedVersion)"
              >
                {{ restoring ? '恢复中…' : '恢复该版本' }}
              </button>
            </div>

            <div class="min-h-0 flex-1 overflow-y-auto px-6 py-4">
              <div v-if="detailLoading" class="py-10 text-center text-sm text-ink/40">
                正在读取版本…
              </div>
              <div v-else-if="!detail" class="py-10 text-center text-sm text-ink/40">
                选择一个版本查看全文。
              </div>
              <template v-else>
                <p v-if="compare && diff?.simplified" class="mb-3 text-[11px] text-ink/40">
                  文本较长，已使用简化对比。
                </p>
                <div
                  v-if="compare && diff"
                  class="whitespace-pre-wrap text-sm leading-8 text-ink/80"
                >
                  <span
                    v-for="(part, index) in diff.parts"
                    :key="index"
                    :class="
                      part.type === 'insert'
                        ? 'rounded-sm bg-accent/15 text-accent'
                        : part.type === 'delete'
                          ? 'rounded-sm bg-danger-soft text-danger line-through'
                          : ''
                    "
                    >{{ part.text }}</span
                  >
                </div>
                <div v-else class="whitespace-pre-wrap text-sm leading-8 text-ink/80">
                  {{ detail.contentText || '（空章节）' }}
                </div>
              </template>
            </div>

            <!-- 底部固定：左侧提示与图例按需扩展，开关组用 ml-auto 锚定右侧，避免图例出现时挤动开关 -->
            <div class="flex items-center gap-3 border-t border-line px-6 py-3">
              <span class="shrink-0 text-[11px] text-ink/35">仅保存在本机</span>
              <div v-if="compare" class="flex shrink-0 items-center gap-2 text-[11px] text-ink/45">
                <span class="rounded-sm bg-accent/15 px-1.5 py-0.5 text-accent">恢复后新增</span>
                <span class="rounded-sm bg-danger-soft px-1.5 py-0.5 text-danger">恢复后删除</span>
              </div>
              <div class="ml-auto flex shrink-0 items-center gap-2 text-xs text-ink/60">
                <button
                  type="button"
                  role="switch"
                  :aria-checked="compare"
                  :disabled="!detail"
                  class="relative h-5 w-9 rounded-full transition disabled:cursor-not-allowed disabled:opacity-40"
                  :class="compare ? 'bg-accent' : 'bg-line'"
                  @click="compare = !compare"
                >
                  <span
                    class="absolute left-0.5 top-0.5 h-4 w-4 rounded-full bg-surface transition"
                    :class="compare ? 'translate-x-4' : ''"
                  />
                </button>
                与当前正文对比
              </div>
            </div>

            <div v-if="error" class="px-6 pb-4">
              <ErrorBanner :message="error" />
            </div>
          </div>
        </div>

        <ChapterReplayPanel
          v-else
          :versions="versions"
          :selected-version="selectedVersion"
          :detail="detail"
          :detail-loading="detailLoading"
          :restoring="restoring"
          @select="handleSelect"
          @restore="handleRestore"
        />
      </section>

      <HistorySettingsDialog
        :open="settingsOpen"
        :document-id="documentId"
        @close="settingsOpen = false"
        @updated="emit('refresh')"
      />
    </div>
  </Teleport>
</template>
