<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'

import type { OutlineCategory } from '@/types/app'

const props = defineProps<{
  open: boolean
  creating: boolean
  error: string | null
}>()

const emit = defineEmits<{
  submit: [value: { title: string; category: Exclude<OutlineCategory, 'character'> }]
  close: []
}>()

type CreatableCategory = Exclude<OutlineCategory, 'character'>

const CATEGORY_OPTIONS: Array<{ value: CreatableCategory; label: string; hint: string }> = [
  { value: 'work', label: '作品大纲', hint: '整部作品的主线与结构' },
  { value: 'volume', label: '分卷大纲', hint: '单卷或分册的推进节奏' },
  { value: 'chapter', label: '章节大纲', hint: '单章的情节要点' },
  { value: 'idea', label: '灵感记录', hint: '尚未归入结构的零散想法' },
  { value: 'other', label: '其他大纲', hint: '人物线、时间线等自定义用途' },
]

const title = ref('')
const category = ref<CreatableCategory>('work')
const titleInput = ref<HTMLInputElement | null>(null)

const canSubmit = computed(() => title.value.trim().length > 0 && !props.creating)

watch(
  () => props.open,
  (open) => {
    if (!open) return
    title.value = ''
    category.value = 'work'
    void Promise.resolve().then(() => titleInput.value?.focus())
  },
)

function submit() {
  if (!canSubmit.value) return
  emit('submit', { title: title.value.trim(), category: category.value })
}

function onKeydown(event: KeyboardEvent) {
  if (!props.open || event.key !== 'Escape') return
  event.preventDefault()
  emit('close')
}

onMounted(() => window.addEventListener('keydown', onKeydown))
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown))
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-[60] flex items-center justify-center bg-canvas/70 px-4 py-6 backdrop-blur-sm"
    @click.self="emit('close')"
  >
    <section
      class="w-full max-w-[420px] overflow-hidden rounded-xl border border-line bg-surface shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-labelledby="outline-create-title"
    >
      <header class="flex items-center justify-between border-b border-line px-5 py-3.5">
        <h2 id="outline-create-title" class="text-sm font-medium text-ink">新建大纲</h2>
        <button
          type="button"
          class="rounded px-2 py-1 text-base text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          aria-label="关闭"
          @click="emit('close')"
        >
          ×
        </button>
      </header>

      <div class="px-5 py-4">
        <label class="block">
          <span class="mb-1.5 block text-xs text-ink/60">
            大纲标题 <span class="text-danger">*</span>
          </span>
          <input
            ref="titleInput"
            v-model="title"
            type="text"
            maxlength="200"
            class="w-full rounded-lg border border-line bg-canvas px-3 py-2 text-sm text-ink outline-none placeholder:text-ink/30 focus:border-accent"
            placeholder="例如：第一卷结构"
            @keydown.enter.prevent="submit"
          />
        </label>

        <div class="mt-4">
          <div class="mb-1.5 text-xs text-ink/60">分类</div>
          <div class="space-y-1">
            <button
              v-for="option in CATEGORY_OPTIONS"
              :key="option.value"
              type="button"
              class="flex w-full items-center justify-between gap-3 rounded-lg border px-3 py-2 text-left transition"
              :class="
                category === option.value
                  ? 'border-accent/50 bg-surface-muted'
                  : 'border-line hover:bg-surface-muted'
              "
              @click="category = option.value"
            >
              <span class="text-xs text-ink/75">{{ option.label }}</span>
              <span class="truncate text-[10px] text-ink/35">{{ option.hint }}</span>
            </button>
          </div>
          <p class="mt-1.5 text-[10px] text-ink/35">
            「角色设定」由角色档案绑定的设定文档自动汇总，无需在此新建。
          </p>
        </div>

        <p v-if="error" class="mt-3 rounded border border-danger/30 bg-danger-soft px-2 py-1.5 text-[11px] text-danger">
          {{ error }}
        </p>
      </div>

      <footer class="flex justify-end gap-2 border-t border-line px-5 py-3">
        <button
          type="button"
          class="rounded border border-line px-4 py-1.5 text-xs text-ink/60 transition hover:bg-surface-muted"
          :disabled="creating"
          @click="emit('close')"
        >
          取消
        </button>
        <button
          type="button"
          class="rounded bg-accent px-4 py-1.5 text-xs font-medium text-on-accent transition hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
          :disabled="!canSubmit"
          @click="submit"
        >
          {{ creating ? '创建中…' : '创建并编辑' }}
        </button>
      </footer>
    </section>
  </div>
</template>
