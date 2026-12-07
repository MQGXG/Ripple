<script setup lang="ts">
import { reactive, ref } from 'vue'
import ColorPalette from '@/features/reader/components/ColorPalette.vue'
import {
  createTermHighlight,
  updateTermHighlight,
} from '@/features/reader/services/termHighlights'
import { toIpcError } from '@/services/ipc/invoke'
import { isTermColor, termColors, type TermColor } from '@/theme/termColors'
import { useReaderStore } from '@/features/reader/stores/readerStore'
import type { TermHighlight } from '@/types/app'

const props = defineProps<{
  group?: TermHighlight | null
  initialTerms?: string
}>()

const readerStore = useReaderStore()

const emit = defineEmits<{
  close: []
  saved: [group: TermHighlight]
  split: [group: TermHighlight]
}>()

const form = reactive({
  terms: props.group?.terms.join(', ') ?? props.initialTerms?.trim() ?? '',
  color: (props.group && isTermColor(props.group.color)
    ? props.group.color
    : termColors[0]?.key ?? 'cinnabar') as TermColor,
  scope: (props.group?.bookId ? 'book' : props.group ? 'global' : 'book') as 'book' | 'global',
})
const saving = ref(false)
const error = ref<string | null>(null)

function parseTerms(raw: string): string[] {
  const terms: string[] = []

  for (const part of raw.split(/[,，、;；\n]/)) {
    const term = part.trim()

    if (!term) continue

    if (!terms.some((existing) => existing.toLowerCase() === term.toLowerCase())) {
      terms.push(term)
    }
  }

  return terms
}

async function save() {
  if (saving.value) return

  const terms = parseTerms(form.terms)

  if (terms.length === 0) {
    error.value = '至少输入一个高亮词。'
    return
  }

  saving.value = true
  error.value = null

  try {
    const draft = {
      bookId: form.scope === 'book' ? readerStore.bookId : null,
      color: form.color,
      terms,
    }
    const saved = props.group
      ? await updateTermHighlight(props.group.id, draft)
      : await createTermHighlight(draft)

    emit('saved', saved)
    emit('close')
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-ink/25 p-6"
    @click.self="emit('close')"
  >
    <section
      data-term-highlight-dialog
      class="w-full max-w-md rounded-xl border border-line bg-canvas p-5 shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-label="编辑高亮词"
    >
      <div class="flex items-center justify-between gap-3">
        <div>
          <h2 class="text-sm font-medium">{{ group ? '编辑高亮词' : '新建高亮词' }}</h2>
          <p class="mt-1 text-[11px] text-ink/40">术语用逗号、顿号或换行分隔。</p>
        </div>
        <button
          type="button"
          class="rounded px-2 py-1 text-xs text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          @click="emit('close')"
        >
          关闭
        </button>
      </div>

      <form class="mt-4 space-y-3" @submit.prevent="save">
        <textarea
          v-model="form.terms"
          rows="3"
          placeholder="路明非, 楚子航, 卡塞尔学院"
          aria-label="高亮词"
          class="w-full resize-y rounded-md border border-line bg-surface px-3 py-2 text-sm leading-6 outline-none focus:border-accent"
        ></textarea>

        <div class="flex flex-wrap items-center justify-between gap-3">
          <ColorPalette v-model="form.color" />
          <select
            v-model="form.scope"
            aria-label="高亮词作用范围"
            class="rounded-md border border-line bg-surface px-2 py-1.5 text-xs text-ink/70 outline-none focus:border-accent"
          >
            <option value="book">本书：{{ readerStore.bookTitle }}</option>
            <option value="global">全局：所有书籍</option>
          </select>
        </div>

        <div v-if="group" class="flex flex-wrap items-center gap-2 text-[11px]">
          <button
            v-if="group.bookId && form.scope === 'book'"
            type="button"
            class="rounded border border-accent/30 px-2 py-1 text-accent transition hover:bg-accent/10"
            @click="form.scope = 'global'"
          >
            收藏到全局
          </button>
          <button
            v-if="group.terms.length > 1"
            type="button"
            class="rounded border border-line px-2 py-1 text-ink/50 transition hover:bg-surface-muted hover:text-ink"
            @click="emit('split', group); emit('close')"
          >
            按词拆分
          </button>
        </div>

        <p v-if="error" class="text-xs text-danger">{{ error }}</p>

        <div class="flex justify-end gap-2">
          <button
            type="button"
            class="rounded-md border border-line px-3 py-1.5 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink"
            :disabled="saving"
            @click="emit('close')"
          >
            取消
          </button>
          <button
            type="submit"
            class="rounded-md bg-accent px-3 py-1.5 text-xs font-medium text-on-accent transition hover:opacity-90 disabled:opacity-50"
            :disabled="saving"
          >
            {{ saving ? '保存中…' : '保存高亮词' }}
          </button>
        </div>
      </form>
    </section>
  </div>
</template>
