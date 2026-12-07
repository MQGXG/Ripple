<script setup lang="ts">
import { computed, ref, watch } from 'vue'

import type { WriterWorkGroup } from '@/types/app'

const props = defineProps<{
  open: boolean
  group?: WriterWorkGroup | null
  saving?: boolean
  error?: string | null
}>()

const emit = defineEmits<{
  close: []
  submit: [name: string]
}>()

const name = ref('')

watch(
  () => [props.open, props.group?.id] as const,
  ([isOpen]) => {
    if (!isOpen) return
    name.value = props.group?.name ?? ''
  },
  { immediate: true },
)

const trimmed = computed(() => name.value.trim())
const canSubmit = computed(
  () => trimmed.value.length > 0 && trimmed.value.length <= 40 && !props.saving,
)

function submit() {
  if (!canSubmit.value) return
  emit('submit', trimmed.value)
}
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-50 flex items-center justify-center bg-canvas/70 px-6 backdrop-blur-sm"
    @click.self="emit('close')"
  >
    <section
      class="w-full max-w-sm rounded-lg border border-line bg-surface p-6 shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-label="作品分组"
    >
      <header class="flex items-center justify-between">
        <h2 class="text-base font-semibold text-ink">
          {{ group ? '修改分组' : '新建分组' }}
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

      <label class="mt-5 block text-sm">
        <span class="flex items-center justify-between text-ink/50">
          <span>分组名称</span>
          <span class="text-[10px] text-ink/35">{{ name.length }}/40</span>
        </span>
        <input
          v-model="name"
          type="text"
          maxlength="40"
          class="mt-1 w-full rounded border border-line bg-surface/70 px-3 py-2 text-ink outline-none focus:border-accent"
          placeholder="例如：长篇、短篇、练习"
          @keydown.enter.prevent="submit"
        />
      </label>

      <p v-if="error" class="mt-3 text-xs text-danger">{{ error }}</p>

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
