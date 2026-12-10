<script setup lang="ts">
import { computed, ref, watch } from 'vue'

import {
  listCharacterAppearances,
  scanCharacterAppearances,
} from '@/features/writer/services/characters'
import { toIpcError } from '@/services/ipc/invoke'
import type { CharacterAppearance, CharacterSummary } from '@/types/app'

const props = defineProps<{
  open: boolean
  character: CharacterSummary | null
}>()

const emit = defineEmits<{
  close: []
  openDocument: [documentId: string]
  /** 扫描完成后通知外层刷新出场统计。 */
  refreshed: []
}>()

const appearances = ref<CharacterAppearance[]>([])
const loading = ref(false)
const scanning = ref(false)
const scanned = ref(false)
const error = ref<string | null>(null)

const totalCount = computed(() =>
  appearances.value.reduce((sum, item) => sum + item.occurrenceCount, 0),
)

const progressText = computed(() => {
  if (scanning.value) return '扫描中…'
  if (scanned.value) return '已完成'
  return '待扫描'
})

watch(
  () => [props.open, props.character?.id],
  async () => {
    if (!props.open || !props.character) {
      appearances.value = []
      error.value = null
      scanned.value = false
      return
    }

    await load()
  },
  { immediate: true },
)

async function load() {
  const character = props.character
  if (!character) return

  loading.value = true
  error.value = null

  try {
    appearances.value = await listCharacterAppearances(character.id)
    if (appearances.value.length > 0) scanned.value = true
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

async function rescan() {
  const character = props.character
  if (!character) return

  scanning.value = true
  error.value = null

  try {
    await scanCharacterAppearances(character.workId)
    appearances.value = await listCharacterAppearances(character.id)
    scanned.value = true
    // 整部作品重新扫描会改变所有角色的统计，通知面板刷新列表数据。
    emit('refreshed')
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    scanning.value = false
  }
}
</script>

<template>
  <div
    v-if="open && character"
    class="fixed inset-0 z-[60] flex items-center justify-center bg-canvas/70 px-4 py-6 backdrop-blur-sm"
    @click.self="emit('close')"
  >
    <section
      class="flex max-h-full w-full max-w-[680px] flex-col overflow-hidden rounded-xl border border-line bg-surface shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-labelledby="character-appearances-title"
    >
      <header class="flex items-center justify-between border-b border-line px-5 py-3.5">
        <h2 id="character-appearances-title" class="truncate text-sm font-medium text-ink">
          {{ character.name }} 的出场记录
        </h2>
        <button
          type="button"
          class="rounded px-2 py-1 text-base text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          aria-label="关闭"
          @click="emit('close')"
        >
          ×
        </button>
      </header>

      <div class="min-h-0 flex-1 overflow-y-auto px-5 py-4">
        <div class="grid grid-cols-3 gap-2 rounded-xl border border-line bg-canvas px-2 py-3">
          <div class="text-center">
            <div class="text-base font-medium text-ink">{{ totalCount }}</div>
            <div class="mt-0.5 text-[11px] text-ink/40">出场次数</div>
          </div>
          <div class="border-x border-line text-center">
            <div class="text-base font-medium text-ink">{{ appearances.length }}</div>
            <div class="mt-0.5 text-[11px] text-ink/40">涉及章节</div>
          </div>
          <div class="text-center">
            <div class="text-base font-medium text-ink">{{ progressText }}</div>
            <div class="mt-0.5 text-[11px] text-ink/40">扫描进度</div>
          </div>
        </div>

        <p v-if="error" class="mt-3 rounded border border-danger/30 bg-danger-soft px-3 py-2 text-xs text-danger">
          {{ error }}
        </p>

        <div v-if="loading" class="py-10 text-center text-xs text-ink/40">正在加载…</div>
        <div
          v-else-if="appearances.length === 0"
          class="flex flex-col items-center justify-center py-16 text-center"
        >
          <svg viewBox="0 0 24 24" class="h-10 w-10 text-ink/20" fill="none" stroke="currentColor" stroke-width="1.5">
            <path d="M4 5.5A2.5 2.5 0 0 1 6.5 3H20v16H6.5A2.5 2.5 0 0 0 4 21.5z" />
            <path d="M4 5.5v16M8 7h8M8 11h6" />
          </svg>
          <p class="mt-3 text-xs text-ink/35">暂无出场记录，请先扫描出场统计</p>
        </div>
        <ul v-else class="mt-3 divide-y divide-line overflow-hidden rounded-lg border border-line">
          <li v-for="item in appearances" :key="item.documentId">
            <button
              type="button"
              class="flex w-full items-center justify-between gap-2 bg-canvas px-3 py-2 text-left transition hover:bg-surface-muted"
              :title="`打开《${item.documentTitle}》`"
              @click="emit('openDocument', item.documentId)"
            >
              <span class="min-w-0 flex-1 truncate text-xs text-ink/70">
                {{ item.documentTitle }}
              </span>
              <span class="shrink-0 text-[11px] text-ink/40">
                {{ item.occurrenceCount }} 次
              </span>
            </button>
          </li>
        </ul>
      </div>

      <footer class="flex items-center justify-end gap-2 border-t border-line px-5 py-3">
        <button
          type="button"
          class="rounded-lg border border-line px-3 py-1.5 text-xs text-ink/60 transition hover:border-accent hover:text-ink"
          @click="emit('close')"
        >
          关闭
        </button>
        <button
          type="button"
          class="rounded-lg bg-ink px-4 py-1.5 text-xs font-medium text-canvas transition hover:opacity-90 disabled:opacity-50"
          :disabled="scanning"
          @click="rescan"
        >
          {{ scanning ? '扫描中…' : '重新扫描' }}
        </button>
      </footer>
    </section>
  </div>
</template>
