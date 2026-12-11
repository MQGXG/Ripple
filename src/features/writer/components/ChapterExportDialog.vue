<script setup lang="ts">
import { computed, ref, watch } from 'vue'

import type { ChapterExportFormat } from '@/features/writer/services/chapterExport'

const props = defineProps<{
  open: boolean
  title: string
  saving?: boolean
  error?: string | null
}>()

const emit = defineEmits<{
  close: []
  submit: [payload: { filename: string; format: ChapterExportFormat }]
}>()

const format = ref<ChapterExportFormat>('txt')
const filename = ref('')

watch(
  () => props.open,
  (open) => {
    if (!open) return
    format.value = 'txt'
    filename.value = props.title.trim() || '未命名章节'
  },
  { immediate: true },
)

const extension = computed(() => `.${format.value}`)
const canSubmit = computed(() => filename.value.trim().length > 0)

function submit() {
  if (!canSubmit.value || props.saving) return
  emit('submit', { filename: filename.value.trim(), format: format.value })
}
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-50 flex items-center justify-center bg-canvas/70 px-6 backdrop-blur-sm"
    @click.self="emit('close')"
  >
    <section
      class="w-full max-w-md rounded-lg border border-line bg-surface p-6 shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-label="导出章节"
    >
      <header class="flex items-center justify-between">
        <h2 class="text-base font-semibold text-ink">导出章节</h2>
        <button
          type="button"
          class="rounded px-1.5 text-xl leading-none text-ink/40 transition hover:bg-surface-muted hover:text-ink"
          title="关闭"
          @click="emit('close')"
        >
          ×
        </button>
      </header>

      <div class="mt-5 space-y-4 text-sm">
        <div>
          <p class="text-ink/50">导出格式</p>
          <div class="mt-2 flex gap-4">
            <label class="flex cursor-pointer items-center gap-2 text-ink/70">
              <input
                v-model="format"
                type="radio"
                value="txt"
                class="accent-[var(--ripple-accent)]"
              />
              txt
            </label>
            <label class="flex cursor-pointer items-center gap-2 text-ink/70">
              <input
                v-model="format"
                type="radio"
                value="md"
                class="accent-[var(--ripple-accent)]"
              />
              md
            </label>
            <label class="flex cursor-pointer items-center gap-2 text-ink/70">
              <input
                v-model="format"
                type="radio"
                value="docx"
                class="accent-[var(--ripple-accent)]"
              />
              docx
            </label>
          </div>
          <p class="mt-2 text-xs text-ink/45">
            TXT 为纯文本；Markdown 保留标题、列表与基础格式；DOCX 生成 Word 文档，保留章节标题、段落、列表、表格与图片。
          </p>
        </div>

        <label class="block">
          <span class="text-ink/50">文件名称</span>
          <span class="mt-1 flex items-center gap-2 rounded border border-line bg-canvas px-3 py-1.5">
            <input
              v-model="filename"
              type="text"
              class="min-w-0 flex-1 bg-transparent text-sm text-ink outline-none"
              maxlength="200"
              @keydown.enter.prevent="submit"
            />
            <span class="shrink-0 text-xs text-ink/40">{{ extension }}</span>
          </span>
        </label>

        <p v-if="error" class="text-xs text-danger">{{ error }}</p>
      </div>

      <footer class="mt-6 flex justify-end gap-2 border-t border-line pt-4">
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
          :disabled="saving || !canSubmit"
          @click="submit"
        >
          {{ saving ? '导出中…' : '确定' }}
        </button>
      </footer>
    </section>
  </div>
</template>
