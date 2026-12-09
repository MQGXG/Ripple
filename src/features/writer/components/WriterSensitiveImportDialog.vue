<script setup lang="ts">
import { computed, ref, watch } from 'vue'

import {
  MAX_CUSTOM_WORD_LENGTH,
  MIN_CUSTOM_WORD_LENGTH,
} from '@/features/writer/composables/useWriterSensitiveWords'

const props = defineProps<{
  open: boolean
}>()

const emit = defineEmits<{
  import: [words: string[]]
  close: []
}>()

const text = ref('')
const fileName = ref('')
const error = ref('')
const fileInput = ref<HTMLInputElement | null>(null)

const parsedWords = computed(() => {
  const result: string[] = []
  const seen = new Set<string>()

  for (const line of text.value.split(/\r?\n/)) {
    const trimmed = line.trim()
    if (!trimmed || trimmed.startsWith('#') || trimmed.startsWith('//')) continue

    for (const part of trimmed.split(/[,，;；、]+/)) {
      const word = part.trim()
      const key = word.toLowerCase()

      if (word.length < MIN_CUSTOM_WORD_LENGTH || word.length > MAX_CUSTOM_WORD_LENGTH) continue
      if (seen.has(key)) continue

      seen.add(key)
      result.push(word)
    }
  }

  return result
})

watch(
  () => props.open,
  (open) => {
    if (!open) return

    text.value = ''
    fileName.value = ''
    error.value = ''
  },
)

function pickFile() {
  fileInput.value?.click()
}

async function onFileChange(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''

  if (!file) return

  if (file.size > 512 * 1024) {
    error.value = '文件不能超过 512 KB'
    return
  }

  try {
    text.value = await file.text()
    fileName.value = file.name
    error.value = ''
  } catch {
    error.value = '读取文件失败，请重试或直接粘贴词表'
  }
}

function confirm() {
  if (parsedWords.value.length === 0) {
    error.value = '没有可导入的词条'
    return
  }

  emit('import', parsedWords.value)
  emit('close')
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-[80] flex items-center justify-center bg-canvas/70 px-6 backdrop-blur-sm"
      data-writer-sensitive-import
      @click.self="emit('close')"
    >
      <section
        class="w-[min(540px,calc(100vw-48px))] rounded-xl border border-line bg-surface shadow-2xl"
        role="dialog"
        aria-modal="true"
        aria-label="导入本地自定义词库"
        @keydown.esc.prevent="emit('close')"
      >
        <header class="border-b border-line px-5 py-3">
          <h2 class="text-sm font-semibold text-ink">导入本地自定义词库</h2>
        </header>

        <div class="space-y-3 px-5 py-4 text-xs">
          <button
            type="button"
            class="flex w-full items-center justify-center rounded-md border border-line bg-surface-muted px-3 py-2 text-ink/70 transition hover:bg-surface-muted/70 hover:text-ink"
            @click="pickFile"
          >
            <span v-if="fileName" class="truncate">已选择：{{ fileName }}</span>
            <span v-else>选择 txt 文件</span>
          </button>
          <input
            ref="fileInput"
            type="file"
            accept=".txt,text/plain"
            class="hidden"
            @change="onFileChange"
          />

          <textarea
            v-model="text"
            rows="9"
            class="w-full resize-y rounded-md border border-line bg-canvas px-3 py-2 text-xs text-ink outline-none focus:border-accent"
            placeholder="每行一个词，也支持逗号、顿号、分号分隔"
          />

          <p v-if="error" class="text-danger">{{ error }}</p>
          <p class="text-[11px] text-ink/40">
            空行、# 开头、// 开头会被忽略；单个词最多 {{ MAX_CUSTOM_WORD_LENGTH }} 个字符。
          </p>
        </div>

        <footer class="flex justify-end gap-2 border-t border-line px-5 py-3">
          <button
            type="button"
            class="rounded border border-line px-3 py-1.5 text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
            @click="emit('close')"
          >
            取消
          </button>
          <button
            type="button"
            class="rounded bg-accent px-3 py-1.5 text-xs font-medium text-on-accent transition hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
            :disabled="parsedWords.length === 0"
            @click="confirm"
          >
            导入{{ parsedWords.length > 0 ? ` ${parsedWords.length} 条` : '' }}
          </button>
        </footer>
      </section>
    </div>
  </Teleport>
</template>
