<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'

const props = defineProps<{
  open: boolean
  initialUrl: string
}>()

const emit = defineEmits<{
  save: [url: string]
  remove: []
  close: []
}>()

const value = ref('')
const error = ref('')
const input = ref<HTMLInputElement | null>(null)

const trimmed = computed(() => value.value.trim())
const isValid = computed(() => /^(https?:\/\/|mailto:)/i.test(trimmed.value))

watch(
  () => props.open,
  (open) => {
    if (!open) return

    value.value = props.initialUrl
    error.value = ''
    void nextTick(() => {
      input.value?.focus()
      input.value?.select()
    })
  },
  { immediate: true },
)

function confirm() {
  if (!trimmed.value) {
    error.value = '请输入链接地址'
    return
  }

  if (!isValid.value) {
    error.value = '只支持 http、https 或 mailto 链接'
    return
  }

  emit('save', trimmed.value)
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-[70] flex items-center justify-center bg-canvas/70 px-6 backdrop-blur-sm"
      data-writer-link-dialog
      @click.self="emit('close')"
    >
      <section
        class="w-[min(420px,calc(100vw-48px))] overflow-hidden rounded-lg border border-line bg-surface shadow-xl"
        role="dialog"
        aria-modal="true"
        aria-label="插入链接"
        @keydown.esc.prevent="emit('close')"
      >
        <header class="border-b border-line px-5 py-3">
          <h2 class="text-sm font-semibold text-ink">{{ initialUrl ? '编辑链接' : '插入链接' }}</h2>
        </header>

        <div class="px-5 py-4">
          <label class="mb-1 block text-xs text-ink/50" for="writer-link-input">链接地址</label>
          <input
            id="writer-link-input"
            ref="input"
            v-model="value"
            type="text"
            class="w-full rounded border border-line bg-canvas px-2 py-1.5 text-sm text-ink outline-none focus:border-accent"
            placeholder="https://example.com"
            maxlength="2048"
            autocomplete="off"
            @keydown.enter.prevent="confirm"
          />
          <p v-if="error" class="mt-1.5 text-[11px] text-danger">{{ error }}</p>
          <p v-else class="mt-1.5 text-[11px] text-ink/45">
            选中文字后插入会保留原文案；未选中文字时直接插入链接地址。
          </p>
        </div>

        <footer class="flex justify-end gap-2 border-t border-line px-5 py-3">
          <button
            v-if="initialUrl"
            type="button"
            class="mr-auto rounded border border-line px-3 py-1.5 text-xs text-danger/80 transition hover:bg-danger-soft hover:text-danger"
            @click="emit('remove')"
          >
            移除链接
          </button>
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
            :disabled="!trimmed"
            @click="confirm"
          >
            保存
          </button>
        </footer>
      </section>
    </div>
  </Teleport>
</template>
