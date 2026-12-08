<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'

import type { DocumentVersionDetail, DocumentVersionSummary } from '@/types/app'

const props = defineProps<{
  versions: DocumentVersionSummary[]
  selectedVersion: DocumentVersionSummary | null
  detail: DocumentVersionDetail | null
  detailLoading: boolean
  restoring: boolean
}>()

const emit = defineEmits<{
  select: [version: DocumentVersionSummary]
  restore: [version: DocumentVersionSummary]
}>()

const BASE_INTERVAL_MS = 1400
const speeds = [1, 2, 4] as const

const playing = ref(false)
const speed = ref<number>(1)
let timer: ReturnType<typeof setInterval> | null = null

// 帧回放按时间升序推进：从最早版本写到现在。
const ordered = computed(() => [...props.versions].reverse())

const currentIndex = computed(() => {
  const index = ordered.value.findIndex((version) => version.id === props.selectedVersion?.id)

  return index < 0 ? 0 : index
})

const groups = computed(() => groupByDate(ordered.value))

watch(speed, () => {
  if (playing.value) schedule()
})

onBeforeUnmount(stop)

function groupByDate(versions: DocumentVersionSummary[]) {
  const map = new Map<string, DocumentVersionSummary[]>()

  for (const version of versions) {
    const date = formatDate(version.createdAt)
    const list = map.get(date)

    if (list) {
      list.push(version)
    } else {
      map.set(date, [version])
    }
  }

  return [...map.entries()].map(([date, items]) => ({ date, items }))
}

function formatDate(value: string): string {
  const date = new Date(value)
  return Number.isNaN(date.getTime())
    ? value
    : date.toLocaleDateString('zh-CN', {
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
      })
}

function formatTime(value: string): string {
  const date = new Date(value)
  return Number.isNaN(date.getTime())
    ? value
    : date.toLocaleTimeString('zh-CN', {
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
      })
}

function formatStamp(value: string): string {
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

function selectFrame(version: DocumentVersionSummary) {
  stop()
  emit('select', version)
}

function selectIndex(index: number) {
  const version = ordered.value[index]
  if (version) selectFrame(version)
}

function handleRange(event: Event) {
  const input = event.target as HTMLInputElement
  selectIndex(Number(input.value))
}

function togglePlay() {
  if (playing.value) {
    stop()
  } else {
    start()
  }
}

function start() {
  if (ordered.value.length === 0) return

  if (!props.selectedVersion) emit('select', ordered.value[0])
  playing.value = true
  schedule()
}

function stop() {
  playing.value = false
  clearTimer()
}

function schedule() {
  clearTimer()
  timer = setInterval(stepForward, BASE_INTERVAL_MS / speed.value)
}

function clearTimer() {
  if (timer !== null) {
    clearInterval(timer)
    timer = null
  }
}

function stepForward() {
  const next = ordered.value[currentIndex.value + 1]

  if (!next) {
    stop()
    return
  }

  emit('select', next)
}

function stepBack() {
  stop()
  const previous = ordered.value[currentIndex.value - 1]
  if (previous) emit('select', previous)
}

function stepNext() {
  stop()
  const next = ordered.value[currentIndex.value + 1]
  if (next) emit('select', next)
}
</script>

<template>
  <div class="grid min-h-0 flex-1 grid-cols-[220px_1fr]">
    <aside class="min-h-0 overflow-y-auto border-r border-line">
      <div v-if="versions.length === 0" class="px-4 py-6 text-xs text-ink/40">
        还没有可回放的版本。
      </div>
      <div v-for="group in groups" v-else :key="group.date">
        <div class="px-4 pt-3 pb-1 text-[11px] text-ink/35">{{ group.date }}</div>
        <ul>
          <li v-for="version in group.items" :key="version.id">
            <button
              type="button"
              class="block w-full px-4 py-2 text-left transition"
              :data-version-id="version.id"
              :class="
                selectedVersion?.id === version.id
                  ? 'bg-surface-muted text-ink'
                  : 'text-ink/70 hover:bg-surface-muted'
              "
              @click="selectFrame(version)"
            >
              <div class="text-xs font-medium">{{ formatTime(version.createdAt) }}</div>
              <div class="mt-0.5 text-[11px] text-ink/40">{{ versionLabel(version) }}</div>
            </button>
          </li>
        </ul>
      </div>
    </aside>

    <div class="flex min-h-0 flex-col">
      <div class="flex flex-wrap items-start justify-between gap-3 border-b border-line px-6 py-4">
        <div v-if="selectedVersion">
          <p class="text-sm font-medium text-ink">{{ formatStamp(selectedVersion.createdAt) }}</p>
          <p class="mt-1 text-xs text-ink/45">
            <span v-if="detail">{{ detail.wordCount }} 字 · </span>只读预览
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
          正在读取回放帧…
        </div>
        <div v-else-if="!detail" class="py-10 text-center text-sm text-ink/40">
          选择一个时间点查看内容。
        </div>
        <div v-else class="select-text whitespace-pre-wrap text-sm leading-8 text-ink/80">
          {{ detail.contentText || '（空章节）' }}
        </div>
      </div>

      <div class="border-t border-line px-6 py-3">
        <div class="flex items-center justify-between text-[11px] text-ink/40">
          <span>拖动刻度查看</span>
          <span>{{ currentIndex + 1 }} / {{ ordered.length }}</span>
        </div>

        <input
          type="range"
          min="0"
          :max="Math.max(ordered.length - 1, 0)"
          :value="currentIndex"
          class="mt-2 w-full cursor-pointer accent-[var(--ripple-accent)]"
          :disabled="ordered.length === 0"
          @input="handleRange"
        />

        <div class="mt-2 flex items-center justify-center gap-4 text-ink/70">
          <button
            type="button"
            class="rounded px-2 py-1 text-lg transition hover:bg-surface-muted disabled:opacity-40"
            title="上一帧"
            :disabled="currentIndex <= 0"
            @click="stepBack"
          >
            ⏮
          </button>
          <button
            type="button"
            class="rounded px-3 py-1 text-lg transition hover:bg-surface-muted disabled:opacity-40"
            :disabled="ordered.length === 0"
            :title="playing ? '暂停' : '播放'"
            @click="togglePlay"
          >
            {{ playing ? '⏸' : '▶' }}
          </button>
          <button
            type="button"
            class="rounded px-2 py-1 text-lg transition hover:bg-surface-muted disabled:opacity-40"
            title="下一帧"
            :disabled="currentIndex >= ordered.length - 1"
            @click="stepNext"
          >
            ⏭
          </button>

          <select
            v-model.number="speed"
            class="ml-2 rounded border border-line bg-canvas px-2 py-1 text-xs text-ink outline-none focus:border-accent"
          >
            <option v-for="item in speeds" :key="item" :value="item">{{ item }}x</option>
          </select>
        </div>

        <div class="mt-2 text-center text-[11px] text-ink/30">仅保存在当前设备</div>
      </div>
    </div>
  </div>
</template>
