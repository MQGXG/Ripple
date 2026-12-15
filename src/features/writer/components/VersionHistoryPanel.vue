<script setup lang="ts">
import SidebarResizeHandle from '@/components/ui/SidebarResizeHandle.vue'
import { useResizableWidth } from '@/composables/useResizableWidth'
import WriterNavIcon from '@/features/writer/components/WriterNavIcon.vue'
import type { DocumentVersionSummary } from '@/types/app'

defineProps<{
  versions: DocumentVersionSummary[]
  loading: boolean
  currentRevision: number
}>()

const emit = defineEmits<{
  close: []
  refresh: []
  create: []
  restore: [version: DocumentVersionSummary]
}>()

const PANEL_MIN_WIDTH = 260
const PANEL_MAX_WIDTH = 560
const {
  width: panelWidth,
  resizing,
  onPointerDown: onResizePointerDown,
  onNudge: onResizeNudge,
} = useResizableWidth({
  storageKey: 'ripple.writer.history.width',
  defaultWidth: 288,
  min: PANEL_MIN_WIDTH,
  max: PANEL_MAX_WIDTH,
  side: 'right',
})

function formatTime(value: string): string {
  const date = new Date(value)
  return Number.isNaN(date.getTime())
    ? value
    : date.toLocaleString('zh-CN', {
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
      })
}
</script>

<template>
  <aside
    class="chrome-scope relative flex shrink-0 flex-col border-l border-line bg-canvas"
    :class="{ 'select-none': resizing }"
    :style="{ width: `${panelWidth}px`, maxWidth: '100vw' }"
  >
    <div class="flex items-center justify-between border-b border-line px-4 py-3">
      <div>
        <div class="text-sm font-medium">版本历史</div>
        <div class="mt-0.5 text-xs text-ink/45">当前 revision {{ currentRevision }}</div>
      </div>
      <button
        type="button"
        class="flex h-7 w-7 items-center justify-center rounded text-ink/45 transition hover:bg-surface-muted hover:text-ink"
        title="关闭版本历史"
        aria-label="关闭版本历史"
        @click="emit('close')"
      >
        <WriterNavIcon name="close" />
      </button>
    </div>

    <div class="flex items-center gap-2 border-b border-line px-4 py-2">
      <button
        type="button"
        class="rounded border border-line px-2.5 py-1 text-xs text-ink/70 hover:bg-surface-muted hover:text-ink"
        @click="emit('create')"
      >
        手动快照
      </button>
      <button
        type="button"
        class="rounded px-2 py-1 text-xs text-ink/45 hover:bg-surface-muted hover:text-ink"
        :disabled="loading"
        @click="emit('refresh')"
      >
        刷新
      </button>
    </div>

    <div class="min-h-0 flex-1 overflow-y-auto">
      <div v-if="loading" class="px-4 py-6 text-xs text-ink/40">正在加载版本…</div>
      <div v-else-if="versions.length === 0" class="px-4 py-6 text-xs text-ink/40">
        还没有版本记录。
      </div>
      <ul v-else class="divide-y divide-line">
        <li v-for="version in versions" :key="version.id" class="px-4 py-3">
          <div class="flex items-center justify-between gap-2">
            <div class="text-xs font-medium">
              v{{ version.versionNumber }}
              <span
                v-if="version.isAuto"
                class="ml-1 rounded bg-surface-muted px-1 py-0.5 text-[10px] font-normal text-ink/50"
              >
                自动
              </span>
            </div>
            <button
              type="button"
              class="rounded px-2 py-0.5 text-xs text-accent hover:bg-surface-muted"
              @click="emit('restore', version)"
            >
              恢复
            </button>
          </div>
          <div class="mt-1 text-xs text-ink/45">
            {{ version.changeSummary ?? '自动快照' }} · {{ formatTime(version.createdAt) }}
          </div>
          <p v-if="version.preview" class="mt-1 line-clamp-2 text-xs leading-relaxed text-ink/55">
            {{ version.preview }}
          </p>
        </li>
      </ul>
    </div>

    <div class="border-t border-line px-4 py-2 text-[11px] leading-relaxed text-ink/35">
      自动快照每 10 分钟最多一次，保留最近 20 个；手动与恢复版本保留最近 50 个。
    </div>

    <SidebarResizeHandle
      side="right"
      :width="panelWidth"
      :min="PANEL_MIN_WIDTH"
      :max="PANEL_MAX_WIDTH"
      label="调整版本历史面板宽度"
      @start="onResizePointerDown"
      @nudge="onResizeNudge"
    />
  </aside>
</template>
