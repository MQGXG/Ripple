<script setup lang="ts">
import { computed, ref } from 'vue'
import Button from '@/components/ui/Button.vue'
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

function readNumber(event: Event): number {
  return Number((event.target as HTMLInputElement).value)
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

function commitOpacity(event: Event) {
  persist({ opacity: readNumber(event) })
}

function commitBlur(event: Event) {
  persist({ blur: readNumber(event) })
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
</script>

<template>
  <section>
    <div class="flex items-center justify-between gap-2">
      <div>
        <p class="text-xs text-ink/50">背景图</p>
        <p class="mt-1 text-[11px] leading-5 text-ink/30">
          PNG / JPG / WebP，最大 10 MB；复制到资料库并随备份恢复。
        </p>
      </div>
    </div>

    <div class="mt-2 inline-flex rounded-md border border-line p-1">
      <button
        type="button"
        class="rounded px-3 py-1 text-xs transition disabled:opacity-40"
        :class="
          activeScope === 'book'
            ? 'bg-accent text-on-accent'
            : 'text-ink/60 hover:bg-surface-muted'
        "
        :disabled="!hasBook"
        @click="selectScope('book')"
      >
        本书
      </button>
      <button
        type="button"
        class="rounded px-3 py-1 text-xs transition"
        :class="
          activeScope === 'global'
            ? 'bg-accent text-on-accent'
            : 'text-ink/60 hover:bg-surface-muted'
        "
        @click="selectScope('global')"
      >
        全局
      </button>
    </div>

    <div
      v-if="activeScope === 'book' && !hasBookOverride"
      class="mt-3 rounded border border-dashed border-line px-3 py-3 text-center"
    >
      <p class="text-[11px] leading-5 text-ink/40">本书跟随全局背景图。</p>
      <Button class="mt-2" variant="secondary" size="xs" @click="onCustomize">
        自定义本书
      </Button>
    </div>

    <template v-else>
      <div class="mt-3 flex items-center justify-between gap-2">
        <span class="text-xs text-ink/50">配色明暗</span>
        <div class="inline-flex rounded-md border border-line p-1">
          <button
            type="button"
            class="rounded px-2.5 py-1 text-xs transition"
            :class="
              side === 'light' ? 'bg-accent text-on-accent' : 'text-ink/60 hover:bg-surface-muted'
            "
            @click="side = 'light'"
          >
            亮色
          </button>
          <button
            type="button"
            class="rounded px-2.5 py-1 text-xs transition"
            :class="
              side === 'dark' ? 'bg-accent text-on-accent' : 'text-ink/60 hover:bg-surface-muted'
            "
            @click="side = 'dark'"
          >
            暗色
          </button>
        </div>
      </div>

      <div class="mt-3 flex items-center justify-between gap-2">
        <span class="text-xs text-ink/50">启用背景图</span>
        <Button variant="secondary" size="xs" :disabled="!hasAnyImage" @click="toggleEnabled">
          {{ enabled ? '已开启' : '已关闭' }}
        </Button>
      </div>

      <div class="mt-2 flex items-center justify-between gap-2 rounded border border-line px-2 py-1">
        <span class="truncate text-[11px] text-ink/40">{{ fileName || '未选择图片' }}</span>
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
        <div class="mt-3">
          <div class="flex items-center justify-between">
            <span class="text-xs text-ink/50">透明度</span>
            <span class="text-xs tabular-nums text-ink/45">
              {{ Math.round(slot.opacity * 100) }}%
            </span>
          </div>
          <input
            :value="slot.opacity"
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
                slot.fill === option.value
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
            <span class="text-xs tabular-nums text-ink/45">{{ slot.blur }} px</span>
          </div>
          <input
            :value="slot.blur"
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

      <div class="mt-3 flex justify-end">
        <Button variant="ghost" size="xs" @click="onResetScope">
          {{ activeScope === 'book' ? '恢复跟随全局' : '恢复默认' }}
        </Button>
      </div>
    </template>

    <p v-if="error" class="mt-2 text-[11px] leading-5 text-danger">{{ error }}</p>
  </section>
</template>
