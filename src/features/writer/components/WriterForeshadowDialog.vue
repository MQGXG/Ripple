<script lang="ts">
import type { ForeshadowLocator, ForeshadowStatus } from '@/types/app'

/** 伏笔表单提交值；面板与测试共用。 */
export interface ForeshadowFormValue {
  title: string
  description: string
  status: ForeshadowStatus
  plantedLocator: ForeshadowLocator | null
  recoveredLocator: ForeshadowLocator | null
}
</script>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'

import type { Foreshadow } from '@/types/app'

const props = defineProps<{
  open: boolean
  foreshadow: Foreshadow | null
  saving: boolean
  error: string | null
  /** 新建预设：从正文右键带入埋下位置与「待回收」状态。 */
  presetStatus?: ForeshadowStatus | null
  presetPlantedLocator?: ForeshadowLocator | null
  /** 读取编辑器当前选区；弹窗内「使用当前选区」按钮调用。 */
  captureLocator?: () => ForeshadowLocator | null
}>()

const emit = defineEmits<{
  submit: [value: ForeshadowFormValue]
  close: []
  locate: [locator: ForeshadowLocator]
}>()

const STATUS_OPTIONS: Array<{ value: ForeshadowStatus; label: string; hint: string }> = [
  { value: 'unplanted', label: '待埋下', hint: '还没写进正文' },
  { value: 'planted', label: '待回收', hint: '已埋下，等待呼应' },
  { value: 'recovered', label: '已回收', hint: '伏笔已经兑现' },
]

const title = ref('')
const description = ref('')
const status = ref<ForeshadowStatus>('unplanted')
const plantedLocator = ref<ForeshadowLocator | null>(null)
const recoveredLocator = ref<ForeshadowLocator | null>(null)
const notice = ref<string | null>(null)
const titleInput = ref<HTMLInputElement | null>(null)

const editing = computed(() => props.foreshadow !== null)
const canSubmit = computed(() => title.value.trim().length > 0 && !props.saving)

watch(
  () => props.open,
  (open) => {
    if (!open) return

    const target = props.foreshadow
    title.value = target?.title ?? ''
    description.value = target?.description ?? ''
    status.value = props.presetStatus ?? target?.status ?? 'unplanted'
    plantedLocator.value = target?.plantedLocator ?? props.presetPlantedLocator ?? null
    recoveredLocator.value = target?.recoveredLocator ?? null
    notice.value = null
    void Promise.resolve().then(() => titleInput.value?.focus())
  },
)

function capture(field: 'planted' | 'recovered') {
  const locator = props.captureLocator?.() ?? null

  if (!locator) {
    notice.value = '请先在正文中选中一段文字。'
    return
  }

  notice.value = null
  if (field === 'planted') {
    plantedLocator.value = locator
    if (status.value === 'unplanted') status.value = 'planted'
  } else {
    recoveredLocator.value = locator
    status.value = 'recovered'
  }
}

function locate(locator: ForeshadowLocator) {
  emit('locate', locator)
  emit('close')
}

function submit() {
  if (!canSubmit.value) return

  emit('submit', {
    title: title.value.trim(),
    description: description.value.trim(),
    status: status.value,
    plantedLocator: plantedLocator.value,
    recoveredLocator: recoveredLocator.value,
  })
}

function onKeydown(event: KeyboardEvent) {
  if (!props.open || event.key !== 'Escape') return
  event.preventDefault()
  if (!props.saving) emit('close')
}

onMounted(() => window.addEventListener('keydown', onKeydown))
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown))
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-[60] flex items-center justify-center bg-canvas/70 px-4 py-6 backdrop-blur-sm"
    @click.self="!saving && emit('close')"
  >
    <section
      class="flex max-h-full w-full max-w-[460px] flex-col overflow-hidden rounded-xl border border-line bg-surface shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-labelledby="foreshadow-dialog-title"
    >
      <header class="flex items-center justify-between border-b border-line px-5 py-3.5">
        <h2 id="foreshadow-dialog-title" class="text-sm font-medium text-ink">
          {{ editing ? '编辑伏笔' : '新建伏笔' }}
        </h2>
        <button
          type="button"
          class="rounded px-2 py-1 text-base text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          aria-label="关闭"
          :disabled="saving"
          @click="emit('close')"
        >
          ×
        </button>
      </header>

      <div class="min-h-0 flex-1 overflow-y-auto px-5 py-4">
        <label class="block">
          <span class="mb-1.5 block text-xs text-ink/60">
            伏笔标题 <span class="text-danger">*</span>
          </span>
          <input
            ref="titleInput"
            v-model="title"
            type="text"
            maxlength="200"
            class="w-full rounded-lg border border-line bg-canvas px-3 py-2 text-sm text-ink outline-none placeholder:text-ink/30 focus:border-accent"
            placeholder="例如：旧钥匙的来历"
            @keydown.enter.prevent="submit"
          />
        </label>

        <label class="mt-4 block">
          <span class="mb-1.5 block text-xs text-ink/60">说明</span>
          <textarea
            v-model="description"
            rows="3"
            maxlength="2000"
            class="w-full resize-y rounded-lg border border-line bg-canvas px-3 py-2 text-sm leading-relaxed text-ink outline-none placeholder:text-ink/30 focus:border-accent"
            placeholder="这条伏笔要提示什么、何时回收"
          />
        </label>

        <div class="mt-4">
          <div class="mb-1.5 text-xs text-ink/60">状态</div>
          <div class="grid grid-cols-3 gap-1.5">
            <button
              v-for="option in STATUS_OPTIONS"
              :key="option.value"
              type="button"
              class="rounded-lg border px-2 py-2 text-left transition"
              :class="
                status === option.value
                  ? 'border-accent/50 bg-surface-muted'
                  : 'border-line hover:bg-surface-muted'
              "
              @click="status = option.value"
            >
              <span class="block text-xs text-ink/75">{{ option.label }}</span>
              <span class="mt-0.5 block truncate text-[10px] text-ink/35">{{ option.hint }}</span>
            </button>
          </div>
        </div>

        <section class="mt-4">
          <div class="mb-1.5 flex items-center justify-between">
            <span class="text-xs text-ink/60">埋下原文位置</span>
            <span v-if="plantedLocator" class="text-[10px] text-ink/35">
              {{ plantedLocator.documentTitle }}
            </span>
          </div>
          <div class="rounded-lg border border-line bg-canvas px-3 py-2">
            <p v-if="plantedLocator" class="truncate text-xs text-ink/70" :title="plantedLocator.text">
              「{{ plantedLocator.text }}」
            </p>
            <p v-else class="text-[11px] text-ink/35">尚未记录；可在正文选中文字后点「使用当前选区」。</p>
            <div class="mt-2 flex flex-wrap gap-1.5">
              <button
                type="button"
                class="rounded border border-line px-2 py-0.5 text-[11px] text-ink/60 transition hover:bg-surface-muted hover:text-ink"
                @click="capture('planted')"
              >
                使用当前选区
              </button>
              <button
                v-if="plantedLocator"
                type="button"
                class="rounded border border-line px-2 py-0.5 text-[11px] text-ink/60 transition hover:bg-surface-muted hover:text-ink"
                @click="locate(plantedLocator)"
              >
                定位
              </button>
              <button
                v-if="plantedLocator"
                type="button"
                class="rounded border border-line px-2 py-0.5 text-[11px] text-danger/70 transition hover:bg-danger-soft hover:text-danger"
                @click="plantedLocator = null"
              >
                清除
              </button>
            </div>
          </div>
        </section>

        <section class="mt-3">
          <div class="mb-1.5 flex items-center justify-between">
            <span class="text-xs text-ink/60">回收原文位置</span>
            <span v-if="recoveredLocator" class="text-[10px] text-ink/35">
              {{ recoveredLocator.documentTitle }}
            </span>
          </div>
          <div class="rounded-lg border border-line bg-canvas px-3 py-2">
            <p v-if="recoveredLocator" class="truncate text-xs text-ink/70" :title="recoveredLocator.text">
              「{{ recoveredLocator.text }}」
            </p>
            <p v-else class="text-[11px] text-ink/35">尚未回收；记录后状态会自动切到「已回收」。</p>
            <div class="mt-2 flex flex-wrap gap-1.5">
              <button
                type="button"
                class="rounded border border-line px-2 py-0.5 text-[11px] text-ink/60 transition hover:bg-surface-muted hover:text-ink"
                @click="capture('recovered')"
              >
                使用当前选区
              </button>
              <button
                v-if="recoveredLocator"
                type="button"
                class="rounded border border-line px-2 py-0.5 text-[11px] text-ink/60 transition hover:bg-surface-muted hover:text-ink"
                @click="locate(recoveredLocator)"
              >
                定位
              </button>
              <button
                v-if="recoveredLocator"
                type="button"
                class="rounded border border-line px-2 py-0.5 text-[11px] text-danger/70 transition hover:bg-danger-soft hover:text-danger"
                @click="recoveredLocator = null"
              >
                清除
              </button>
            </div>
          </div>
        </section>

        <p v-if="notice" class="mt-3 rounded border border-line bg-surface-muted px-2 py-1.5 text-[11px] text-ink/55">
          {{ notice }}
        </p>
        <p v-if="error" class="mt-3 rounded border border-danger/30 bg-danger-soft px-2 py-1.5 text-[11px] text-danger">
          {{ error }}
        </p>
      </div>

      <footer class="flex justify-end gap-2 border-t border-line px-5 py-3">
        <button
          type="button"
          class="rounded border border-line px-4 py-1.5 text-xs text-ink/60 transition hover:bg-surface-muted"
          :disabled="saving"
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
          {{ saving ? '保存中…' : '保存' }}
        </button>
      </footer>
    </section>
  </div>
</template>
