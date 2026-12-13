<script setup lang="ts">
import { computed, ref } from 'vue'
import Button from '@/components/ui/Button.vue'
import { toIpcError } from '@/services/ipc/invoke'
import type { WriterBackgroundFill } from '@/types/app'
import {
  useWriterBackground,
  type WriterBackgroundSide,
} from '@/features/writer/services/writerBackground'

const { state, busy, preview, previewPair, save, chooseImage, clearImage, reset } =
  useWriterBackground()

const side = ref<WriterBackgroundSide>('light')
const error = ref<string | null>(null)

const fillOptions: Array<{ value: WriterBackgroundFill; label: string }> = [
  { value: 'cover', label: '铺满' },
  { value: 'contain', label: '完整' },
  { value: 'tile', label: '平铺' },
]

const slot = computed(() => state.value[side.value])
const enabled = computed(() => state.value.enabled)
const hasAnyImage = computed(
  () => Boolean(state.value.light.relativePath || state.value.dark.relativePath),
)
const fileName = computed(() => slot.value.relativePath?.split('/').pop() ?? '')

function run(action: () => Promise<unknown>) {
  error.value = null
  void action().catch((cause) => {
    error.value = toIpcError(cause).message
  })
}

function persist(patch: Parameters<typeof preview>[1]) {
  preview(side.value, patch)
  run(() => save())
}

function toggleEnabled() {
  if (!hasAnyImage.value) return
  previewPair({ enabled: !state.value.enabled })
  run(() => save())
}

function onChoose() {
  run(() => chooseImage(side.value))
}

function onClear() {
  run(() => clearImage(side.value))
}

function onReset() {
  run(() => reset())
}

function segmentClass(active: boolean): string {
  return active
    ? 'bg-accent text-on-accent shadow-sm'
    : 'text-ink/55 hover:bg-surface-muted hover:text-ink'
}
</script>

<template>
  <div class="space-y-3">
    <div class="flex items-center justify-between gap-2">
      <span class="text-xs text-ink/55">背景图明暗侧</span>
      <div class="flex rounded-lg border border-line/70 bg-surface/60 p-1">
        <button
          v-for="option in [
            { value: 'light', label: '亮色' },
            { value: 'dark', label: '暗色' },
          ]"
          :key="option.value"
          type="button"
          class="rounded-md px-2.5 py-1 text-xs transition"
          :class="segmentClass(side === option.value)"
          :aria-pressed="side === option.value"
          @click="side = option.value as WriterBackgroundSide"
        >
          {{ option.label }}
        </button>
      </div>
    </div>

    <button
      type="button"
      class="flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted disabled:cursor-not-allowed disabled:opacity-50"
      role="switch"
      :aria-checked="enabled"
      :disabled="!hasAnyImage"
      @click="toggleEnabled"
    >
      <span class="text-ink/70">启用码字台背景图</span>
      <span class="h-4 w-7 rounded-full transition" :class="enabled ? 'bg-accent' : 'bg-line'">
        <span
          class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition"
          :class="enabled ? 'ml-3.5' : 'ml-0.5'"
        />
      </span>
    </button>

    <div
      class="flex items-center justify-between gap-2 rounded-lg border border-line/70 bg-surface/60 px-2.5 py-2"
    >
      <span class="min-w-0 truncate text-[11px] text-ink/40">{{ fileName || '未选择图片' }}</span>
      <div class="flex shrink-0 items-center gap-1">
        <Button variant="secondary" size="xs" :disabled="busy" @click="onChoose">
          {{ slot.relativePath ? '更换' : '选择' }}
        </Button>
        <Button v-if="slot.relativePath" variant="ghost" size="xs" :disabled="busy" @click="onClear">
          移除
        </Button>
      </div>
    </div>

    <template v-if="slot.relativePath">
      <div>
        <div class="mb-1 flex items-center justify-between text-xs">
          <span class="text-ink/60">透明度</span>
          <span class="text-ink/45">{{ Math.round(slot.opacity * 100) }}%</span>
        </div>
        <input
          type="range"
          :min="5"
          :max="100"
          :step="5"
          :value="Math.round(slot.opacity * 100)"
          class="h-1.5 w-full cursor-pointer appearance-none rounded-full bg-line accent-accent"
          @input="preview(side, { opacity: Number(($event.target as HTMLInputElement).value) / 100 })"
          @change="persist({ opacity: Number(($event.target as HTMLInputElement).value) / 100 })"
        />
      </div>

      <div class="flex items-center justify-between gap-2">
        <span class="text-xs text-ink/55">填充方式</span>
        <div class="flex rounded-lg border border-line/70 bg-surface/60 p-1">
          <button
            v-for="option in fillOptions"
            :key="option.value"
            type="button"
            class="rounded-md px-2 py-1 text-xs transition"
            :class="segmentClass(slot.fill === option.value)"
            :aria-pressed="slot.fill === option.value"
            @click="persist({ fill: option.value })"
          >
            {{ option.label }}
          </button>
        </div>
      </div>

      <div>
        <div class="mb-1 flex items-center justify-between text-xs">
          <span class="text-ink/60">模糊</span>
          <span class="text-ink/45">{{ slot.blur }} px</span>
        </div>
        <input
          type="range"
          :min="0"
          :max="24"
          :step="2"
          :value="slot.blur"
          class="h-1.5 w-full cursor-pointer appearance-none rounded-full bg-line accent-accent"
          @input="preview(side, { blur: Number(($event.target as HTMLInputElement).value) })"
          @change="persist({ blur: Number(($event.target as HTMLInputElement).value) })"
        />
      </div>
    </template>

    <p class="text-[11px] leading-5 text-ink/40">
      码字台背景图与设置 · 外观的背景图相互独立，按当前明暗侧选图；只接受 PNG / JPG / WebP（≤ 10 MB），图片托管在资料库中。
    </p>

    <div class="flex justify-end">
      <Button variant="ghost" size="xs" @click="onReset">恢复默认</Button>
    </div>

    <p v-if="error" class="text-[11px] leading-5 text-danger">{{ error }}</p>
  </div>
</template>
