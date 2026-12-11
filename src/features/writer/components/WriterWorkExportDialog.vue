<script setup lang="ts">
import { computed, ref, watch } from 'vue'

import type { WriterWork } from '@/types/app'

export type WriterWorkExportMode = 'single' | 'folder' | 'docx'

export interface WriterWorkExportOptions {
  coverPage: boolean
  includeToc: boolean
  pageNumbers: boolean
}

const props = defineProps<{
  open: boolean
  work?: WriterWork | null
  saving?: boolean
  error?: string | null
}>()

const emit = defineEmits<{
  close: []
  submit: [payload: { mode: WriterWorkExportMode; options: WriterWorkExportOptions }]
}>()

const mode = ref<WriterWorkExportMode>('single')
const coverPage = ref(false)
const includeToc = ref(false)
const pageNumbers = ref(false)

watch(
  () => props.open,
  (open) => {
    if (!open) return

    mode.value = 'single'
    coverPage.value = false
    includeToc.value = false
    pageNumbers.value = false
  },
  { immediate: true },
)

function submit() {
  emit('submit', {
    mode: mode.value,
    options: {
      coverPage: coverPage.value,
      includeToc: includeToc.value,
      pageNumbers: pageNumbers.value,
    },
  })
}

const fileName = computed(() => {
  const title = props.work?.title?.trim() || '未命名作品'

  if (mode.value === 'single') return `${title}.md`
  if (mode.value === 'docx') return `${title}.docx`

  return `${title}/`
})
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
      aria-label="导出作品"
    >
      <header class="flex items-center justify-between">
        <h2 class="text-base font-semibold text-ink">导出作品</h2>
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
          <p class="text-ink/50">导出方式</p>
          <div class="mt-2 space-y-2">
            <label
              class="flex cursor-pointer items-start gap-2 rounded border px-3 py-2 transition"
              :class="
                mode === 'single'
                  ? 'border-accent bg-surface-muted'
                  : 'border-line hover:bg-surface-muted'
              "
            >
              <input v-model="mode" type="radio" value="single" class="mt-0.5 accent-[var(--ripple-accent)]" />
              <span>
                <span class="block text-ink">单文件 Markdown</span>
                <span class="mt-0.5 block text-xs text-ink/45">
                  所有章节合并为一个 .md，适合分享或备份。
                </span>
              </span>
            </label>

            <label
              class="flex cursor-pointer items-start gap-2 rounded border px-3 py-2 transition"
              :class="
                mode === 'docx'
                  ? 'border-accent bg-surface-muted'
                  : 'border-line hover:bg-surface-muted'
              "
            >
              <input v-model="mode" type="radio" value="docx" class="mt-0.5 accent-[var(--ripple-accent)]" />
              <span>
                <span class="block text-ink">单文件 Word (.docx)</span>
                <span class="mt-0.5 block text-xs text-ink/45">
                  所有章节合并为一个 .docx，保留分卷 / 章节标题、列表、表格与图片，适合投稿。
                </span>
              </span>
            </label>

            <label
              class="flex cursor-pointer items-start gap-2 rounded border px-3 py-2 transition"
              :class="
                mode === 'folder'
                  ? 'border-accent bg-surface-muted'
                  : 'border-line hover:bg-surface-muted'
              "
            >
              <input v-model="mode" type="radio" value="folder" class="mt-0.5 accent-[var(--ripple-accent)]" />
              <span>
                <span class="block text-ink">分章文件夹</span>
                <span class="mt-0.5 block text-xs text-ink/45">
                  每章一个 .md，并生成 0000-目录.md。
                </span>
              </span>
            </label>
          </div>
        </div>

        <div v-if="mode === 'docx'" class="rounded border border-line bg-surface-muted px-3 py-2">
          <p class="text-xs text-ink/45">Word 选项</p>
          <div class="mt-2 grid gap-2 text-xs text-ink/70 sm:grid-cols-3">
            <label class="flex cursor-pointer items-center gap-2">
              <input v-model="coverPage" type="checkbox" class="accent-[var(--ripple-accent)]" />
              封面单独一页
            </label>
            <label class="flex cursor-pointer items-center gap-2">
              <input v-model="includeToc" type="checkbox" class="accent-[var(--ripple-accent)]" />
              生成目录
            </label>
            <label class="flex cursor-pointer items-center gap-2">
              <input v-model="pageNumbers" type="checkbox" class="accent-[var(--ripple-accent)]" />
              页脚页码
            </label>
          </div>
          <p class="mt-1 text-[11px] leading-4 text-ink/40">
            目录需要在 Word 中右键“更新域”后显示完整内容。
          </p>
        </div>

        <div>
          <p class="text-ink/50">导出内容</p>
          <p class="mt-1 text-xs text-ink/45">
            本次导出全部活动章节；大纲尚未接入，不导出未实现的内容。
          </p>
        </div>

        <div class="rounded border border-line bg-surface-muted px-3 py-2">
          <p class="text-xs text-ink/45">
            {{ mode === 'folder' ? '文件夹' : '文件名' }}
          </p>
          <p class="mt-0.5 truncate text-sm text-ink">{{ fileName }}</p>
        </div>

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
          :disabled="saving"
          @click="submit"
        >
          {{ saving ? '导出中…' : '确定' }}
        </button>
      </footer>
    </section>
  </div>
</template>
