<script setup lang="ts">
import { computed, ref, watch } from 'vue'

import { libraryAssetUrl } from '@/services/ipc/assets'
import { open as openFileDialog } from '@/platform/dialog'
import type { WriterWork } from '@/types/app'

export interface WriterWorkFormValue {
  title: string
  author: string
  description: string
  coverSourcePath: string | null
  clearCover: boolean
}

const props = defineProps<{
  open: boolean
  mode: 'create' | 'edit'
  work?: WriterWork | null
  saving?: boolean
  error?: string | null
}>()

const emit = defineEmits<{
  close: []
  submit: [value: WriterWorkFormValue]
}>()

const title = ref('')
const author = ref('')
const description = ref('')
const coverSourcePath = ref<string | null>(null)
const clearCover = ref(false)

watch(
  () => [props.open, props.work?.id, props.mode] as const,
  ([isOpen]) => {
    if (!isOpen) return

    title.value = props.work?.title ?? ''
    author.value = props.work?.author ?? ''
    description.value = props.work?.description ?? ''
    coverSourcePath.value = null
    clearCover.value = false
  },
  { immediate: true },
)

const coverUrl = computed(() => {
  if (clearCover.value) return null
  return props.work?.coverPath ? libraryAssetUrl(props.work.coverPath) : null
})

const trimmedTitle = computed(() => title.value.trim())
const canSubmit = computed(
  () => trimmedTitle.value.length > 0 && trimmedTitle.value.length <= 40 && !props.saving,
)

const canRemoveCover = computed(
  () => props.mode === 'edit' && Boolean(props.work?.coverPath) && !clearCover.value,
)

async function pickCover() {
  const path = await openFileDialog({
    multiple: false,
    filters: [{ name: '图片', extensions: ['png', 'jpg', 'jpeg', 'webp'] }],
  })

  if (!path || Array.isArray(path)) return

  coverSourcePath.value = path
  clearCover.value = false
}

function submit() {
  if (!canSubmit.value) return

  emit('submit', {
    title: trimmedTitle.value,
    author: author.value.trim(),
    description: description.value.trim(),
    coverSourcePath: coverSourcePath.value,
    clearCover: clearCover.value,
  })
}

function removeCover() {
  coverSourcePath.value = null
  clearCover.value = true
}

function undoRemoveCover() {
  clearCover.value = false
}
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-50 flex items-center justify-center bg-canvas/70 px-6 backdrop-blur-sm"
    @click.self="emit('close')"
  >
    <section
      class="flex max-h-[88vh] w-full max-w-2xl flex-col overflow-y-auto rounded-lg border border-line bg-surface p-6 shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-label="作品信息"
    >
      <header class="flex items-center justify-between">
        <h2 class="text-base font-semibold text-ink">
          {{ mode === 'create' ? '新建作品' : '编辑作品' }}
        </h2>
        <button
          type="button"
          class="rounded px-1.5 text-xl leading-none text-ink/40 transition hover:bg-surface-muted hover:text-ink"
          title="关闭"
          @click="emit('close')"
        >
          ×
        </button>
      </header>

      <div class="mt-5 flex gap-6">
        <div class="w-36 shrink-0">
          <div
            class="relative aspect-[3/4] overflow-hidden rounded-md border border-line bg-surface-muted"
          >
            <img
              v-if="coverUrl"
              :src="coverUrl"
              alt=""
              class="h-full w-full object-cover"
            />
            <span v-else class="writer-work-cover flex h-full flex-col justify-between p-3">
              <span class="text-[9px] tracking-[0.3em] text-ink/30">RIPPLE</span>
              <span class="flex flex-1 items-center justify-center">
                <span class="writer-work-cover-title text-base">
                  {{ trimmedTitle || '作品名称' }}
                </span>
              </span>
              <span class="truncate text-right text-[10px] text-ink/40">
                {{ author.trim() || '未署名' }}
              </span>
            </span>
          </div>

          <button
            type="button"
            class="mt-2 w-full rounded border border-line px-2 py-1 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink"
            @click="pickCover"
          >
            选择封面
          </button>
          <button
            v-if="coverSourcePath"
            type="button"
            class="mt-1 w-full rounded px-2 py-1 text-xs text-ink/50 transition hover:bg-surface-muted hover:text-ink"
            @click="coverSourcePath = null"
          >
            取消新封面
          </button>
          <button
            v-if="canRemoveCover"
            type="button"
            class="mt-1 w-full rounded px-2 py-1 text-xs text-danger/70 transition hover:bg-danger-soft hover:text-danger"
            @click="removeCover"
          >
            移除封面
          </button>
          <button
            v-if="clearCover"
            type="button"
            class="mt-1 w-full rounded px-2 py-1 text-xs text-ink/50 transition hover:bg-surface-muted hover:text-ink"
            @click="undoRemoveCover"
          >
            保留原封面
          </button>

          <p v-if="coverSourcePath" class="mt-1 break-all text-[10px] leading-relaxed text-ink/40">
            已选择封面，保存后生效
          </p>
          <p v-else-if="clearCover" class="mt-1 text-[10px] text-ink/40">保存后移除封面</p>
        </div>

        <div class="min-w-0 flex-1 space-y-4">
          <label class="block text-sm">
            <span class="flex items-center justify-between text-ink/50">
              <span>作品名称（必填）</span>
              <span class="text-[10px] text-ink/35">{{ title.length }}/40</span>
            </span>
            <input
              v-model="title"
              type="text"
              maxlength="40"
              class="mt-1 w-full rounded border border-line bg-surface/70 px-3 py-2 text-ink outline-none focus:border-accent"
              placeholder="例如：山河故人"
              @keydown.enter.prevent="submit"
            />
          </label>

          <label class="block text-sm">
            <span class="flex items-center justify-between text-ink/50">
              <span>作者名（可选）</span>
              <span class="text-[10px] text-ink/35">{{ author.length }}/40</span>
            </span>
            <input
              v-model="author"
              type="text"
              maxlength="40"
              class="mt-1 w-full rounded border border-line bg-surface/70 px-3 py-2 text-ink outline-none focus:border-accent"
              placeholder="署名会显示在作品卡片上"
            />
          </label>

          <label class="block text-sm">
            <span class="flex items-center justify-between text-ink/50">
              <span>简介（可选）</span>
              <span class="text-[10px] text-ink/35">{{ description.length }}/600</span>
            </span>
            <textarea
              v-model="description"
              rows="5"
              maxlength="600"
              class="mt-1 w-full resize-none rounded border border-line bg-surface/70 px-3 py-2 text-ink outline-none focus:border-accent"
              placeholder="一句话说明这个故事"
            />
          </label>

          <p v-if="error" class="text-xs text-danger">{{ error }}</p>
        </div>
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
          :disabled="!canSubmit"
          @click="submit"
        >
          {{ saving ? '保存中…' : '确定' }}
        </button>
      </footer>
    </section>
  </div>
</template>
