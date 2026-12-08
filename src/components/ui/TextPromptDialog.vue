<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    title: string
    label?: string
    initialValue?: string
    placeholder?: string
    confirmText?: string
    maxLength?: number
  }>(),
  {
    label: '',
    initialValue: '',
    placeholder: '',
    confirmText: '确定',
    maxLength: 120,
  },
)

const emit = defineEmits<{
  confirm: [value: string]
  close: []
}>()

const value = ref('')
const input = ref<HTMLInputElement | null>(null)

const trimmed = computed(() => value.value.trim())
const canConfirm = computed(() => trimmed.value.length > 0)

watch(
  () => props.open,
  (open) => {
    if (!open) return

    value.value = props.initialValue
    void nextTick(() => {
      input.value?.focus()
      input.value?.select()
    })
  },
  { immediate: true },
)

function confirm() {
  if (!canConfirm.value) return
  emit('confirm', trimmed.value)
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-[70] flex items-center justify-center bg-canvas/70 px-6 backdrop-blur-sm"
      @click.self="emit('close')"
    >
      <section
        class="w-[min(420px,calc(100vw-48px))] overflow-hidden rounded-lg border border-line bg-surface shadow-xl"
        role="dialog"
        aria-modal="true"
        :aria-label="title"
      >
        <header class="border-b border-line px-5 py-3">
          <h2 class="text-sm font-semibold text-ink">{{ title }}</h2>
        </header>

        <div class="px-5 py-4">
          <label v-if="label" class="mb-1 block text-xs text-ink/50">{{ label }}</label>
          <input
            ref="input"
            v-model="value"
            type="text"
            class="w-full rounded border border-line bg-canvas px-2 py-1.5 text-sm text-ink outline-none focus:border-accent"
            :placeholder="placeholder"
            :maxlength="maxLength"
            @keydown.enter.prevent="confirm"
            @keydown.esc.prevent="emit('close')"
          />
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
            :disabled="!canConfirm"
            @click="confirm"
          >
            {{ confirmText }}
          </button>
        </footer>
      </section>
    </div>
  </Teleport>
</template>
