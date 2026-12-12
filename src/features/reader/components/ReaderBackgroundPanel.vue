<script setup lang="ts">
import { computed, ref } from 'vue'
import Button from '@/components/ui/Button.vue'
import ReaderIcon from '@/features/reader/components/ReaderIcon.vue'
import ReaderSettingRange from '@/features/reader/components/ReaderSettingRange.vue'
import ReaderSettingSwitch from '@/features/reader/components/ReaderSettingSwitch.vue'
import { toIpcError } from '@/services/ipc/invoke'
import {
  useReaderBackground,
  type ReaderBackgroundScope,
  type ReaderBackgroundSide,
} from '@/features/reader/services/readerBackground'
import type { ReaderBackgroundFill } from '@/types/app'

const {
  state,
  currentBookId,
  busy,
  getPair,
  previewSlot,
  previewPair,
  save,
  chooseImage,
  clearImage,
  reset,
  customizeBook,
} = useReaderBackground()

const scope = ref<ReaderBackgroundScope>('book')
const side = ref<ReaderBackgroundSide>('light')
const error = ref<string | null>(null)

const fillOptions: Array<{ value: ReaderBackgroundFill; label: string }> = [
  { value: 'cover', label: '铺满' },
  { value: 'contain', label: '完整' },
  { value: 'tile', label: '平铺' },
]

const hasBook = computed(() => Boolean(currentBookId.value))
const hasBookOverride = computed(() => state.value.book !== null)
const activeScope = computed<ReaderBackgroundScope>(() =>
  scope.value === 'book' && hasBook.value ? 'book' : 'global',
)
const pair = computed(() =>
  activeScope.value === 'book' ? state.value.book : state.value.global,
)
const editable = computed(() => activeScope.value === 'global' || hasBookOverride.value)
const slot = computed(() => (editable.value && pair.value ? pair.value[side.value] : null))
const enabled = computed(() => Boolean(pair.value?.enabled))
const hasAnyImage = computed(
  () => Boolean(pair.value?.light.relativePath || pair.value?.dark.relativePath),
)
const fileName = computed(() => slot.value?.relativePath?.split('/').pop() ?? '')

function run(action: () => Promise<unknown>) {
  error.value = null
  void action().catch((cause) => {
    error.value = toIpcError(cause).message
  })
}

function selectScope(next: ReaderBackgroundScope) {
  if (next === 'book' && !hasBook.value) return
  scope.value = next
}

function preview(patch: Parameters<typeof previewSlot>[2]) {
  previewSlot(activeScope.value, side.value, patch)
}

function persist(patch: Parameters<typeof previewSlot>[2]) {
  preview(patch)
  const current = getPair(activeScope.value)
  if (current) void run(() => save(activeScope.value, current))
}

function toggleEnabled() {
  const current = pair.value
  if (!current || !hasAnyImage.value) return
  previewPair(activeScope.value, { enabled: !current.enabled })
  const next = getPair(activeScope.value)
  if (next) void run(() => save(activeScope.value, next))
}

function selectFill(fill: ReaderBackgroundFill) {
  persist({ fill })
}

function commitOpacity(value: number) {
  persist({ opacity: value })
}

function commitBlur(value: number) {
  persist({ blur: value })
}

function onChoose() {
  run(() => chooseImage(activeScope.value, side.value))
}

function onClear() {
  run(() => clearImage(activeScope.value, side.value))
}

function onCustomize() {
  run(() => customizeBook())
}

function onResetScope() {
  run(() => reset(activeScope.value))
}

function segmentClass(active: boolean): string {
  return active
    ? 'bg-accent text-on-accent shadow-sm'
    : 'text-ink/55 hover:bg-surface-muted hover:text-ink'
}
</script>

<template>
  <div class="space-y-3">
    <div class="flex rounded-lg border border-line/70 bg-surface/60 p-1">
      <button
        type="button"
        class="flex-1 rounded-md px-2 py-1.5 text-xs transition disabled:cursor-not-allowed disabled:opacity-40"
        :class="segmentClass(activeScope === 'book')"
        :disabled="!hasBook"
        @click="selectScope('book')"
      >
        本书
      </button>
      <button
        type="button"
        class="flex-1 rounded-md px-2 py-1.5 text-xs transition"
        :class="segmentClass(activeScope === 'global')"
        @click="selectScope('global')"
      >
        全局
      </button>
    </div>

    <div
      v-if="activeScope === 'book' && !hasBookOverride"
      class="rounded-lg border border-dashed border-line px-3 py-4 text-center"
    >
      <ReaderIcon name="image" class="mx-auto h-5 w-5 text-ink/25" />
      <p class="mt-1.5 text-[11px] leading-5 text-ink/40">本书跟随全局背景图。</p>
      <Button class="mt-2" variant="secondary" size="xs" @click="onCustomize">
        自定义本书
      </Button>
    </div>

    <template v-else>
      <div class="flex items-center justify-between gap-2">
        <span class="text-xs text-ink/55">配色明暗</span>
        <div class="flex rounded-lg border border-line/70 bg-surface/60 p-1">
          <button
            type="button"
            class="rounded-md px-2.5 py-1 text-xs transition"
            :class="segmentClass(side === 'light')"
            @click="side = 'light'"
          >
            亮色
          </button>
          <button
            type="button"
            class="rounded-md px-2.5 py-1 text-xs transition"
            :class="segmentClass(side === 'dark')"
            @click="side = 'dark'"
          >
            暗色
          </button>
        </div>
      </div>

      <ReaderSettingSwitch
        label="启用背景图"
        description="关闭后保留图片，但阅读页不显示。"
        :model-value="enabled"
        :disabled="!hasAnyImage"
        @update:model-value="toggleEnabled"
      />

      <div
        class="flex items-center justify-between gap-2 rounded-lg border border-line/70 bg-surface/60 px-2.5 py-2"
      >
        <span class="flex min-w-0 items-center gap-1.5 text-[11px] text-ink/40">
          <ReaderIcon name="image" class="h-3.5 w-3.5 shrink-0" />
          <span class="truncate">{{ fileName || '未选择图片' }}</span>
        </span>
        <div class="flex shrink-0 items-center gap-1">
          <Button variant="secondary" size="xs" :disabled="busy" @click="onChoose">
            {{ slot?.relativePath ? '更换' : '选择' }}
          </Button>
          <Button
            v-if="slot?.relativePath"
            variant="ghost"
            size="xs"
            :disabled="busy"
            @click="onClear"
          >
            移除
          </Button>
        </div>
      </div>

      <template v-if="slot">
        <ReaderSettingRange
          label="透明度"
          :model-value="slot.opacity"
          :min="0.05"
          :max="1"
          :step="0.05"
          :value-text="`${Math.round(slot.opacity * 100)}%`"
          @update:model-value="preview({ opacity: $event })"
          @change="commitOpacity"
        />

        <div class="flex items-center justify-between gap-2">
          <span class="text-xs text-ink/55">填充方式</span>
          <div class="flex rounded-lg border border-line/70 bg-surface/60 p-1">
            <button
              v-for="option in fillOptions"
              :key="option.value"
              type="button"
              class="rounded-md px-2 py-1 text-xs transition"
              :class="segmentClass(slot.fill === option.value)"
              @click="selectFill(option.value)"
            >
              {{ option.label }}
            </button>
          </div>
        </div>

        <ReaderSettingRange
          label="模糊"
          :model-value="slot.blur"
          :min="0"
          :max="24"
          :step="2"
          :value-text="`${slot.blur} px`"
          @update:model-value="preview({ blur: $event })"
          @change="commitBlur"
        />
      </template>

      <div class="flex justify-end">
        <Button variant="ghost" size="xs" @click="onResetScope">
          <ReaderIcon name="reset" class="h-3.5 w-3.5" />
          {{ activeScope === 'book' ? '恢复跟随全局' : '恢复默认' }}
        </Button>
      </div>
    </template>

    <p v-if="error" class="text-[11px] leading-5 text-danger">{{ error }}</p>
  </div>
</template>
