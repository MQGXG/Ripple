<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'

import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import {
  cleanupDocumentHistory,
  getDocumentHistoryStats,
  type HistoryCleanupScope,
} from '@/features/writer/services/documentHistory'
import {
  AUTO_RETENTION_OPTIONS,
  loadHistoryPreferences,
  MANUAL_RETENTION_OPTIONS,
  MAX_BYTES_OPTIONS,
  saveHistoryPreferences,
  SNAPSHOT_INTERVAL_OPTIONS,
  type HistoryPreferences,
} from '@/features/writer/services/historyPreferences'
import { toIpcError } from '@/services/ipc/invoke'
import type { DocumentHistoryStats } from '@/types/app'
import { formatBytes } from '@/utils/format'

const props = defineProps<{
  open: boolean
  documentId: string | null
}>()

const emit = defineEmits<{
  close: []
  updated: []
}>()

const preferences = ref<HistoryPreferences>(loadHistoryPreferences())
const stats = ref<DocumentHistoryStats | null>(null)
const loading = ref(false)
const busy = ref(false)
const error = ref<string | null>(null)
const notice = ref<string | null>(null)
const olderThanDays = ref(30)

const intervalOptions = computed(() =>
  withCurrent(SNAPSHOT_INTERVAL_OPTIONS, preferences.value.autoSnapshotMinutes),
)
const autoRetentionOptions = computed(() =>
  withCurrent(AUTO_RETENTION_OPTIONS, preferences.value.autoRetention),
)
const manualRetentionOptions = computed(() =>
  withCurrent(MANUAL_RETENTION_OPTIONS, preferences.value.manualRetention),
)
const maxBytesOptions = computed(() => {
  const list: Array<{ value: number; label: string }> = MAX_BYTES_OPTIONS.map((option) => ({
    ...option,
  }))

  if (!list.some((option) => option.value === preferences.value.maxBytes)) {
    list.push({
      value: preferences.value.maxBytes,
      label: formatBytes(preferences.value.maxBytes),
    })
  }

  return list.sort((left, right) => left.value - right.value)
})

watch(
  () => props.open,
  (open) => {
    if (!open) {
      window.removeEventListener('keydown', onKeydown)
      return
    }

    preferences.value = loadHistoryPreferences()
    error.value = null
    notice.value = null
    window.addEventListener('keydown', onKeydown)
    void loadStats()
  },
  { immediate: true },
)

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKeydown)
})

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape' && props.open) {
    event.preventDefault()
    emit('close')
  }
}

async function loadStats() {
  loading.value = true

  try {
    stats.value = await getDocumentHistoryStats(props.documentId)
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

function persist() {
  saveHistoryPreferences(preferences.value)
}

async function runCleanup(scope: HistoryCleanupScope) {
  const message = cleanupMessage(scope)
  if (!message || !window.confirm(message)) return

  busy.value = true
  error.value = null
  notice.value = null

  try {
    const result = await cleanupDocumentHistory({
      scope,
      documentId: props.documentId ?? undefined,
      olderThanDays: olderThanDays.value,
    })

    notice.value = `已清理 ${result.removed} 条自动快照，释放 ${formatBytes(result.freedBytes)}`
    await loadStats()
    emit('updated')
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    busy.value = false
  }
}

function cleanupMessage(scope: HistoryCleanupScope): string | null {
  if (scope === 'document') {
    if (!props.documentId) return null
    return '将清理本章的自动快照。手动版本和本章最新一条版本会保留。继续？'
  }

  if (scope === 'olderThan') {
    return `将清理 ${olderThanDays.value} 天前的自动快照。手动版本会保留。继续？`
  }

  return '将清理所有章节的自动快照。手动版本和每章最新一条版本会保留。继续？'
}

function withCurrent(options: readonly number[], current: number): number[] {
  const list = [...options]

  if (!list.includes(current)) list.push(current)

  return list.sort((left, right) => left - right)
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-[60] flex items-center justify-center bg-canvas/70 px-6 backdrop-blur-sm"
      @click.self="emit('close')"
    >
      <section
        class="flex max-h-[min(720px,calc(100vh-64px))] w-[min(460px,calc(100vw-48px))] flex-col overflow-hidden rounded-lg border border-line bg-surface shadow-xl"
        role="dialog"
        aria-modal="true"
        aria-label="历史设置"
      >
        <header class="flex items-center justify-between border-b border-line px-5 py-3">
          <h2 class="text-base font-semibold text-ink">历史设置</h2>
          <button
            type="button"
            class="rounded px-2 text-xl leading-none text-ink/40 transition hover:bg-surface-muted hover:text-ink"
            title="关闭"
            @click="emit('close')"
          >
            ×
          </button>
        </header>

        <div class="min-h-0 flex-1 overflow-y-auto px-5 py-4 text-sm">
          <section>
            <h3 class="text-sm font-medium text-ink">历史备份</h3>

            <p class="mt-3 text-xs leading-relaxed text-ink/60">
              <template v-if="loading">正在统计占用…</template>
              <template v-else-if="stats">
                本机约 {{ formatBytes(stats.totalBytes) }}，共
                {{ formatBytes(preferences.maxBytes) }}。
              </template>
              <template v-else>暂时无法统计占用。</template>
            </p>
            <p v-if="stats" class="mt-1 text-xs leading-relaxed text-ink/45">
              其中本章约 {{ formatBytes(stats.documentBytes) }}；正文有变化时，约每
              {{ preferences.autoSnapshotMinutes }} 分钟保存一次。
            </p>

            <div class="mt-4 space-y-3">
              <label class="flex items-center justify-between gap-3">
                <span class="text-ink/70">每章保留自动版本</span>
                <select
                  v-model.number="preferences.autoRetention"
                  class="w-32 rounded border border-line bg-canvas px-2 py-1.5 text-sm text-ink outline-none focus:border-accent"
                  @change="persist"
                >
                  <option v-for="option in autoRetentionOptions" :key="option" :value="option">
                    {{ option }} 份
                  </option>
                </select>
              </label>

              <label class="flex items-center justify-between gap-3">
                <span class="text-ink/70">手动/恢复版本保留</span>
                <select
                  v-model.number="preferences.manualRetention"
                  class="w-32 rounded border border-line bg-canvas px-2 py-1.5 text-sm text-ink outline-none focus:border-accent"
                  @change="persist"
                >
                  <option v-for="option in manualRetentionOptions" :key="option" :value="option">
                    {{ option }} 份
                  </option>
                </select>
              </label>

              <label class="flex items-center justify-between gap-3">
                <span class="text-ink/70">自动快照间隔</span>
                <select
                  v-model.number="preferences.autoSnapshotMinutes"
                  class="w-32 rounded border border-line bg-canvas px-2 py-1.5 text-sm text-ink outline-none focus:border-accent"
                  @change="persist"
                >
                  <option v-for="option in intervalOptions" :key="option" :value="option">
                    {{ option }} 分钟
                  </option>
                </select>
              </label>

              <label class="flex items-center justify-between gap-3">
                <span class="text-ink/70">容量上限</span>
                <select
                  v-model.number="preferences.maxBytes"
                  class="w-32 rounded border border-line bg-canvas px-2 py-1.5 text-sm text-ink outline-none focus:border-accent"
                  @change="persist"
                >
                  <option
                    v-for="option in maxBytesOptions"
                    :key="option.value"
                    :value="option.value"
                  >
                    {{ option.label }}
                  </option>
                </select>
              </label>
            </div>
          </section>

          <section class="mt-5 border-t border-line pt-4">
            <h3 class="text-sm font-medium text-ink">清理自动备份</h3>

            <div class="mt-3 space-y-2">
              <button
                type="button"
                class="block w-full rounded px-2 py-1.5 text-left text-xs text-danger transition hover:bg-danger-soft disabled:cursor-not-allowed disabled:opacity-50"
                :disabled="busy || loading || !documentId"
                @click="runCleanup('document')"
              >
                清空本章自动备份（保留本章最新一条）
              </button>

              <div class="flex items-center gap-2">
                <select
                  v-model.number="olderThanDays"
                  class="w-28 rounded border border-line bg-canvas px-2 py-1.5 text-xs text-ink outline-none focus:border-accent"
                >
                  <option :value="7">7 天前</option>
                  <option :value="30">30 天前</option>
                  <option :value="90">90 天前</option>
                  <option :value="180">180 天前</option>
                </select>
                <button
                  type="button"
                  class="rounded px-2 py-1.5 text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink disabled:cursor-not-allowed disabled:opacity-50"
                  :disabled="busy || loading"
                  @click="runCleanup('olderThan')"
                >
                  清理以上时间的自动备份
                </button>
              </div>

              <button
                type="button"
                class="block w-full rounded px-2 py-1.5 text-left text-xs text-danger transition hover:bg-danger-soft disabled:cursor-not-allowed disabled:opacity-50"
                :disabled="busy || loading"
                @click="runCleanup('all')"
              >
                清空所有章节的自动备份
              </button>
            </div>

            <p
              v-if="notice"
              class="mt-3 rounded bg-surface-muted px-2 py-1.5 text-[11px] text-ink/60"
            >
              {{ notice }}
            </p>
            <div v-if="error" class="mt-3">
              <ErrorBanner :message="error" />
            </div>

            <p class="mt-3 text-[11px] leading-relaxed text-ink/35">
              只清理自动快照；手动版本、恢复版本和每章最新一条版本不会被删除。
            </p>
          </section>
        </div>

        <footer class="border-t border-line px-5 py-3 text-[11px] text-ink/35">
          仅保存在当前设备
        </footer>
      </section>
    </div>
  </Teleport>
</template>
