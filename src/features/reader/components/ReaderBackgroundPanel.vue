<script setup lang="ts">
import { computed, ref } from 'vue'
import Button from '@/components/ui/Button.vue'
import type { ReaderBackground, ReaderBackgroundFill } from '@/types/app'
import { toIpcError } from '@/services/ipc/invoke'
import { useReaderBackground } from '@/features/reader/services/readerBackground'

const { background, busy, load, save, chooseImage, clear } = useReaderBackground()

const error = ref<string | null>(null)

const fillOptions: Array<{ value: ReaderBackgroundFill; label: string }> = [
  { value: 'cover', label: '铺满' },
  { value: 'contain', label: '完整' },
  { value: 'tile', label: '平铺' },
]

const fileName = computed(() => {
  const path = background.value.relativePath
  return path ? path.split('/').pop() ?? path : ''
})

async function run(action: () => Promise<unknown>) {
  error.value = null

  try {
    await action()
  } catch (cause) {
    error.value = toIpcError(cause).message
  }
}

function preview(patch: Partial<ReaderBackground>) {
  background.value = { ...background.value, ...patch }
}

function readNumber(event: Event): number {
  return Number((event.target as HTMLInputElement).value)
}

function toggleEnabled() {
  void run(() => save({ enabled: !background.value.enabled }))
}

function onChoose() {
  void run(() => chooseImage())
}

function onClear() {
  void run(() => clear())
}

function commitOpacity(event: Event) {
  const opacity = readNumber(event)
  preview({ opacity })
  void run(() => save({ opacity }))
}

function commitBlur(event: Event) {
  const blur = readNumber(event)
  preview({ blur })
  void run(() => save({ blur }))
}

function selectFill(fill: ReaderBackgroundFill) {
  preview({ fill })
  void run(() => save({ fill }))
}

void load()
</script>

<template>
  <section>
    <div class="flex items-center justify-between gap-2">
      <div>
        <p class="text-xs text-ink/50">背景图</p>
        <p class="mt-1 text-[11px] leading-5 text-ink/30">
          复制到资料库并随备份恢复；PNG / JPG / WebP，最大 10 MB。
        </p>
      </div>
      <Button variant="secondary" size="xs" :disabled="busy" @click="onChoose">
        {{ background.relativePath ? '更换' : '选择图片' }}
      </Button>
    </div>

    <div
      v-if="background.relativePath"
      class="mt-2 flex items-center justify-between gap-2 rounded border border-line px-2 py-1"
    >
      <span class="truncate text-[11px] text-ink/40">{{ fileName }}</span>
      <Button variant="ghost" size="xs" :disabled="busy" @click="onClear">移除</Button>
    </div>

    <div class="mt-3 flex items-center justify-between gap-2">
      <span class="text-xs text-ink/50">启用背景图</span>
      <Button
        variant="secondary"
        size="xs"
        :disabled="!background.relativePath"
        @click="toggleEnabled"
      >
        {{ background.enabled ? '已开启' : '已关闭' }}
      </Button>
    </div>

    <template v-if="background.relativePath">
      <div class="mt-3">
        <div class="flex items-center justify-between">
          <span class="text-xs text-ink/50">透明度</span>
          <span class="text-xs tabular-nums text-ink/45">
            {{ Math.round(background.opacity * 100) }}%
          </span>
        </div>
        <input
          :value="background.opacity"
          type="range"
          min="0.05"
          max="1"
          step="0.05"
          class="mt-2 w-full accent-accent"
          aria-label="背景图透明度"
          @input="preview({ opacity: readNumber($event) })"
          @change="commitOpacity"
        />
      </div>

      <div class="mt-3 flex items-center justify-between gap-2">
        <span class="text-xs text-ink/50">填充方式</span>
        <div class="inline-flex rounded-md border border-line p-1">
          <button
            v-for="option in fillOptions"
            :key="option.value"
            type="button"
            class="rounded px-2.5 py-1 text-xs transition"
            :class="
              background.fill === option.value
                ? 'bg-accent text-on-accent'
                : 'text-ink/60 hover:bg-surface-muted'
            "
            @click="selectFill(option.value)"
          >
            {{ option.label }}
          </button>
        </div>
      </div>

      <div class="mt-3">
        <div class="flex items-center justify-between">
          <span class="text-xs text-ink/50">模糊</span>
          <span class="text-xs tabular-nums text-ink/45">{{ background.blur }} px</span>
        </div>
        <input
          :value="background.blur"
          type="range"
          min="0"
          max="24"
          step="2"
          class="mt-2 w-full accent-accent"
          aria-label="背景图模糊"
          @input="preview({ blur: readNumber($event) })"
          @change="commitBlur"
        />
      </div>
    </template>

    <p v-if="error" class="mt-2 text-[11px] leading-5 text-danger">{{ error }}</p>
  </section>
</template>
