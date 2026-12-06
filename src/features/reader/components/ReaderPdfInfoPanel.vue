<script setup lang="ts">
import { computed } from 'vue'
import type { PdfMetadata } from '@/features/reader/services/pdfReader'
import { formatBytes } from '@/utils/format'

const props = defineProps<{
  title: string
  fileName: string
  pageCount: number
  fileSize: number
  metadata: PdfMetadata | null
}>()

const emit = defineEmits<{ close: [] }>()

function formatPdfDate(value: string | null): string | null {
  if (!value) return null

  const match = value.match(/^D:(\d{4})(\d{2})?(\d{2})?(\d{2})?(\d{2})?(\d{2})?/)
  if (!match) return value

  const [, year, month = '01', day = '01', hour = '00', minute = '00'] = match
  return `${year}-${month}-${day} ${hour}:${minute}`
}

const rows = computed(() => {
  const metadata = props.metadata

  return [
    { label: '书名', value: props.title },
    { label: '文件名', value: props.fileName },
    { label: '页数', value: props.pageCount > 0 ? `${props.pageCount} 页` : null },
    { label: '文件大小', value: props.fileSize > 0 ? formatBytes(props.fileSize) : null },
    { label: 'PDF 标题', value: metadata?.title ?? null },
    { label: '作者', value: metadata?.author ?? null },
    { label: '主题', value: metadata?.subject ?? null },
    { label: '关键词', value: metadata?.keywords ?? null },
    { label: '创建者', value: metadata?.creator ?? null },
    { label: '生成器', value: metadata?.producer ?? null },
    { label: '创建时间', value: formatPdfDate(metadata?.creationDate ?? null) },
    { label: '修改时间', value: formatPdfDate(metadata?.modificationDate ?? null) },
  ]
})
</script>

<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-ink/25 p-6"
    @click.self="emit('close')"
  >
    <section
      data-reader-pdf-info
      class="flex max-h-[86vh] w-full max-w-xl flex-col overflow-hidden rounded-xl border border-line bg-canvas shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-label="PDF 信息"
    >
      <header class="flex items-center justify-between border-b border-line px-5 py-3">
        <div>
          <h2 class="text-sm font-medium">PDF 信息</h2>
          <p class="mt-1 text-[11px] text-ink/40">元数据由文档内嵌信息读取，可能为空。</p>
        </div>
        <button
          type="button"
          class="rounded px-2 py-1 text-xs text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          @click="emit('close')"
        >
          关闭
        </button>
      </header>

      <dl class="min-h-0 flex-1 space-y-2 overflow-y-auto p-5">
        <div
          v-for="row in rows"
          :key="row.label"
          class="grid grid-cols-[6rem_1fr] gap-3 rounded-lg border border-line bg-surface/50 px-3 py-2"
        >
          <dt class="text-xs text-ink/45">{{ row.label }}</dt>
          <dd class="break-words text-sm text-ink/75">
            {{ row.value ?? '未提供' }}
          </dd>
        </div>
      </dl>
    </section>
  </div>
</template>
