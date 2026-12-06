<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import ReaderRsvpIcon from '@/features/reader/components/ReaderRsvpIcon.vue'
import { rsvpLimits, type RsvpWord } from '@/features/reader/services/rsvp'
import { readerPreferenceLimits } from '@/features/reader/services/readerPreferences'

interface RsvpChapter {
  value: number
  label: string
}

const props = defineProps<{
  word: RsvpWord | null
  words: RsvpWord[]
  text: string
  index: number
  total: number
  wpm: number
  fontSize: number
  punctuationPause: number
  paused: boolean
  loading: boolean
  label: string
  chapters: RsvpChapter[]
  chapterIndex: number
}>()

const emit = defineEmits<{
  toggle: []
  close: []
  seek: [index: number]
  'set-wpm': [value: number]
  'set-font-size': [value: number]
  'set-punctuation-pause': [value: number]
  'select-chapter': [value: number]
}>()

const CONTEXT_BEFORE = 70
const CONTEXT_AFTER = 40
const CONTEXT_STORAGE_KEY = 'ripple.reader.rsvp.contextOpen'
const WPM_OPTIONS = Array.from(
  { length: Math.floor((rsvpLimits.max - rsvpLimits.min) / 50) + 1 },
  (_, index) => rsvpLimits.min + index * 50,
)
const PUNCTUATION_OPTIONS = [0, 40, 80, 120, 160, 200]

const root = ref<HTMLElement | null>(null)
const contextPanel = ref<HTMLElement | null>(null)
const progressBar = ref<HTMLElement | null>(null)
const contextOpen = ref(true)
const showWpmMenu = ref(false)
const showChapterMenu = ref(false)
const showSettings = ref(false)
const draggingProgress = ref(false)

const parts = computed(() => {
  if (!props.word) return { before: '', pivot: '', after: '' }

  const chars = Array.from(props.word.text)
  const pivot = Math.min(Math.max(0, props.word.pivot), Math.max(0, chars.length - 1))

  return {
    before: chars.slice(0, pivot).join(''),
    pivot: chars[pivot] ?? '',
    after: chars.slice(pivot + 1).join(''),
  }
})

const contextStart = computed(() => {
  const start = Math.max(0, props.index - CONTEXT_BEFORE)

  return props.words[start]?.start ?? 0
})

const contextEnd = computed(() => {
  const end = Math.min(props.total - 1, props.index + CONTEXT_AFTER)

  return props.words[end]?.end ?? props.text.length
})

const beforeText = computed(() =>
  props.text.slice(contextStart.value, props.word?.start ?? contextStart.value),
)
const currentText = computed(() =>
  props.word ? props.text.slice(props.word.start, props.word.end) : '',
)
const afterText = computed(() =>
  props.word ? props.text.slice(props.word.end, contextEnd.value) : '',
)
const hasMoreBefore = computed(() => contextStart.value > 0)
const hasMoreAfter = computed(() => contextEnd.value < props.text.length)

const progressPercent = computed(() =>
  props.total > 0 ? Math.min(100, Math.max(0, ((props.index + 1) / props.total) * 100)) : 0,
)

const progressLabel = computed(
  () => `${formatNumber(props.index + 1)} / ${formatNumber(props.total)} 词`,
)

const remainingLabel = computed(() => {
  if (props.total <= 0) return ''

  const remaining = Math.max(0, props.total - props.index - 1)
  const seconds = Math.round((remaining / Math.max(1, props.wpm)) * 60)

  return `剩余 ${formatDuration(seconds)}`
})

const wordStyle = computed(() => ({
  fontSize: `${props.fontSize}rem`,
  lineHeight: 1.05,
}))

const wordSideOffset = computed(() =>
  /[\u3400-\u9fff]/.test(props.word?.text ?? '') ? '0.45em' : '0.3em',
)

const wpmOptions = computed(() => {
  const options = [...WPM_OPTIONS]

  if (!options.includes(props.wpm)) options.push(props.wpm)

  return options.sort((left, right) => left - right)
})

function formatNumber(value: number): string {
  return Math.max(0, value).toLocaleString('zh-CN')
}

function formatDuration(totalSeconds: number): string {
  if (totalSeconds < 60) return `${totalSeconds}s`

  const minutes = Math.floor(totalSeconds / 60)
  const seconds = totalSeconds % 60

  return seconds === 0 ? `${minutes}m` : `${minutes}m ${seconds}s`
}

function seek(index: number): void {
  emit('seek', Math.min(Math.max(0, index), Math.max(0, props.total - 1)))
}

function setWpm(value: number): void {
  emit('set-wpm', value)
}

function adjustWpm(delta: number): void {
  setWpm(props.wpm + delta)
}

function selectChapter(value: number): void {
  showChapterMenu.value = false
  emit('select-chapter', value)
}

function toggleContext(): void {
  contextOpen.value = !contextOpen.value
}

function closeMenus(): void {
  showWpmMenu.value = false
  showChapterMenu.value = false
}

function onProgressPointerDown(event: PointerEvent): void {
  const bar = progressBar.value

  if (!bar) return

  draggingProgress.value = true
  bar.setPointerCapture?.(event.pointerId)
  seekFromClientX(event.clientX)
}

function onProgressPointerMove(event: PointerEvent): void {
  if (!draggingProgress.value) return

  seekFromClientX(event.clientX)
}

function onProgressPointerUp(event: PointerEvent): void {
  if (!draggingProgress.value) return

  draggingProgress.value = false
  progressBar.value?.releasePointerCapture?.(event.pointerId)
}

function seekFromClientX(clientX: number): void {
  const bar = progressBar.value

  if (!bar || props.total <= 1) return

  const rect = bar.getBoundingClientRect()
  const ratio = Math.min(1, Math.max(0, (clientX - rect.left) / rect.width))

  seek(Math.round(ratio * (props.total - 1)))
}

function changeFontSize(delta: number): void {
  const limits = readerPreferenceLimits.rsvpFontSize
  const next = Math.min(limits.max, Math.max(limits.min, props.fontSize + delta))

  emit('set-font-size', Number(next.toFixed(2)))
}

function stopEvent(event: KeyboardEvent): void {
  event.preventDefault()
  event.stopPropagation()
}

function onKeydown(event: KeyboardEvent): void {
  if (event.key === ' ' || event.key === 'Spacebar') {
    stopEvent(event)
    emit('toggle')
    return
  }

  if (event.key === 'ArrowLeft') {
    stopEvent(event)
    seek(props.index + (event.shiftKey ? -15 : -1))
    return
  }

  if (event.key === 'ArrowRight') {
    stopEvent(event)
    seek(props.index + (event.shiftKey ? 15 : 1))
    return
  }

  if (event.key === 'ArrowUp') {
    stopEvent(event)
    adjustWpm(rsvpLimits.step)
    return
  }

  if (event.key === 'ArrowDown') {
    stopEvent(event)
    adjustWpm(-rsvpLimits.step)
    return
  }

  if (event.key === ',' ) {
    stopEvent(event)
    seek(props.index - 1)
    return
  }

  if (event.key === '.') {
    stopEvent(event)
    seek(props.index + 1)
    return
  }

  if (event.key === 'Escape') {
    stopEvent(event)

    if (showWpmMenu.value || showChapterMenu.value || showSettings.value) {
      showWpmMenu.value = false
      showChapterMenu.value = false
      showSettings.value = false
      return
    }

    emit('close')
  }
}

function scrollContextToCurrent(): void {
  if (!contextOpen.value) return

  void nextTick(() => {
    const panel = contextPanel.value
    const current = panel?.querySelector<HTMLElement>('[data-current-context-word]')

    if (!panel || !current) return

    const panelRect = panel.getBoundingClientRect()
    const currentRect = current.getBoundingClientRect()
    const offset = currentRect.top - panelRect.top

    panel.scrollTop += offset - panel.clientHeight / 2 + currentRect.height / 2
  })
}

watch(
  () => [props.index, contextOpen.value] as const,
  () => scrollContextToCurrent(),
)

watch(contextOpen, (open) => {
  try {
    localStorage.setItem(CONTEXT_STORAGE_KEY, open ? '1' : '0')
  } catch {
    // 上下文开关写入失败不阻断快读。
  }
})

onMounted(() => {
  try {
    const stored = localStorage.getItem(CONTEXT_STORAGE_KEY)

    if (stored === '0' || stored === '1') contextOpen.value = stored === '1'
  } catch {
    // 读取失败使用默认展开。
  }

  void nextTick(() => {
    root.value?.focus()
    scrollContextToCurrent()
  })
})

onBeforeUnmount(() => {
  draggingProgress.value = false
})
</script>

<template>
  <div
    ref="root"
    data-rsvp-overlay
    :data-rsvp-index="index"
    :data-rsvp-total="total"
    class="fixed inset-0 z-50 flex select-none flex-col bg-canvas text-ink outline-none"
    tabindex="0"
    role="dialog"
    aria-modal="true"
    aria-label="快读模式"
    @keydown="onKeydown"
  >
    <div
      v-if="showWpmMenu || showChapterMenu"
      class="fixed inset-0 z-40"
      aria-hidden="true"
      @click="closeMenus"
    ></div>

    <header
      class="relative z-50 flex shrink-0 items-center gap-2 border-b border-line px-3 py-2 md:gap-3 md:px-5 md:py-3"
    >
      <button
        type="button"
        class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full text-ink/60 transition hover:bg-surface-muted hover:text-ink"
        aria-label="退出快读"
        @click="emit('close')"
      >
        <ReaderRsvpIcon name="close" class="h-5 w-5" />
      </button>

      <div class="relative min-w-0 flex-1">
        <button
          v-if="chapters.length > 0"
          data-rsvp-chapter-button
          type="button"
          class="flex w-full items-center gap-1.5 rounded-full border border-line bg-surface-muted/60 px-3 py-1.5 text-sm transition hover:bg-surface-muted"
          aria-haspopup="listbox"
          :aria-expanded="showChapterMenu"
          @click="showChapterMenu = !showChapterMenu; showWpmMenu = false"
        >
          <span class="min-w-0 flex-1 truncate text-left">{{ label }}</span>
          <ReaderRsvpIcon name="chevron-down" class="h-3.5 w-3.5 text-ink/40" />
        </button>
        <div
          v-else
          class="flex w-full min-w-0 items-center gap-1.5 rounded-full border border-line bg-surface-muted/60 px-3 py-1.5 text-sm"
        >
          <span class="min-w-0 flex-1 truncate">{{ label }}</span>
        </div>

        <div
          v-if="showChapterMenu"
          class="absolute inset-x-0 top-full z-50 mt-1.5 max-h-64 overflow-y-auto rounded-xl border border-line bg-canvas p-1 shadow-xl"
          role="listbox"
          aria-label="选择章节"
        >
          <button
            v-for="chapter in chapters"
            :key="chapter.value"
            type="button"
            class="block w-full rounded-lg px-3 py-2 text-left text-sm transition"
            :class="
              chapter.value === chapterIndex
                ? 'bg-accent/15 font-semibold text-accent'
                : 'text-ink/70 hover:bg-surface-muted'
            "
            role="option"
            :aria-selected="chapter.value === chapterIndex"
            @click="selectChapter(chapter.value)"
          >
            {{ chapter.label }}
          </button>
        </div>
      </div>

      <div class="relative shrink-0">
        <button
          data-rsvp-wpm-button
          type="button"
          class="flex items-center gap-1 rounded-full border border-line bg-surface-muted/60 px-3 py-1.5 text-sm tabular-nums transition hover:bg-surface-muted"
          aria-label="选择阅读速度"
          aria-haspopup="listbox"
          :aria-expanded="showWpmMenu"
          @click="showWpmMenu = !showWpmMenu; showChapterMenu = false"
        >
          <span class="font-semibold">{{ wpm }}</span>
          <span class="text-xs text-ink/40">WPM</span>
          <ReaderRsvpIcon name="chevron-down" class="h-3 w-3 text-ink/40" />
        </button>

        <div
          v-if="showWpmMenu"
          class="absolute end-0 top-full z-50 mt-1.5 w-60 rounded-xl border border-line bg-canvas p-3 shadow-xl"
          role="listbox"
          aria-label="阅读速度"
        >
          <div class="flex items-center justify-between gap-2">
            <button
              type="button"
              class="flex h-8 w-8 items-center justify-center rounded-full text-ink/60 transition hover:bg-surface-muted hover:text-ink"
              aria-label="减速"
              @click="adjustWpm(-rsvpLimits.step)"
            >
              <ReaderRsvpIcon name="minus" class="h-4 w-4" />
            </button>
            <span class="text-sm font-semibold tabular-nums">{{ wpm }} WPM</span>
            <button
              type="button"
              class="flex h-8 w-8 items-center justify-center rounded-full text-ink/60 transition hover:bg-surface-muted hover:text-ink"
              aria-label="加速"
              @click="adjustWpm(rsvpLimits.step)"
            >
              <ReaderRsvpIcon name="plus" class="h-4 w-4" />
            </button>
          </div>

          <input
            :value="wpm"
            type="range"
            :min="rsvpLimits.min"
            :max="rsvpLimits.max"
            :step="rsvpLimits.step"
            class="mt-3 w-full accent-accent"
            aria-label="阅读速度滑块"
            @input="setWpm(Number(($event.target as HTMLInputElement).value))"
          />

          <div class="mt-2 grid grid-cols-4 gap-1">
            <button
              v-for="option in wpmOptions"
              :key="option"
              type="button"
              class="rounded-md px-1 py-1 text-xs tabular-nums transition"
              :class="
                option === wpm
                  ? 'bg-accent text-on-accent'
                  : 'text-ink/55 hover:bg-surface-muted hover:text-ink'
              "
              @click="setWpm(option)"
            >
              {{ option }}
            </button>
          </div>
        </div>
      </div>
    </header>

    <div
      v-if="!loading && words.length > 0"
      class="mx-3 mt-2 shrink-0 overflow-hidden rounded-xl border border-line bg-surface-muted/40 md:mx-4"
    >
      <button
        type="button"
        class="flex w-full items-center gap-2 px-3 py-2 text-xs font-semibold uppercase tracking-wide text-ink/45 transition hover:text-ink/70 md:px-4 md:py-3"
        :aria-expanded="contextOpen"
        :aria-label="contextOpen ? '收起上下文' : '展开上下文'"
        @click="toggleContext"
      >
        <ReaderRsvpIcon name="list" class="h-4 w-4" />
        <span class="flex-1 text-left">上下文</span>
        <ReaderRsvpIcon
          name="chevron-down"
          class="h-3.5 w-3.5 transition-transform duration-200"
          :class="contextOpen ? 'rotate-180' : ''"
        />
      </button>

      <div
        v-if="contextOpen"
        ref="contextPanel"
        data-rsvp-context
        class="max-h-[20vh] select-text overflow-y-auto whitespace-pre-wrap px-3 pb-3 text-left text-base leading-relaxed text-ink/70 md:px-4 md:pb-4 md:text-lg"
        aria-label="上下文内容"
      >
        <span v-if="hasMoreBefore" class="text-ink/30">… </span>
        <span v-text="beforeText"></span>
        <span
          data-current-context-word
          class="rounded-sm bg-accent/15 font-semibold text-accent"
          v-text="currentText"
        ></span>
        <span v-text="afterText"></span>
        <span v-if="hasMoreAfter" class="text-ink/30"> …</span>
      </div>
    </div>

    <div class="flex min-h-0 w-full flex-1 flex-col items-center justify-center px-4 py-3 md:px-6">
      <div class="flex min-h-0 w-full flex-1 flex-col items-center justify-center">
        <div class="w-px flex-1 bg-ink/15" aria-hidden="true"></div>

        <div class="flex w-full flex-col items-center justify-center py-4">
          <div
            v-if="loading"
            class="animate-pulse text-4xl font-semibold text-ink/35"
          >
            加载中…
          </div>
          <div
            v-else
            data-rsvp-word-display
            class="relative flex min-h-[1.2em] w-full max-w-[90vw] items-center justify-center whitespace-nowrap font-semibold tracking-wide"
            :style="wordStyle"
          >
            <span
              class="absolute max-w-[calc(50%-1.5rem)] overflow-hidden text-ellipsis text-right text-ink/55"
              :style="{ right: `calc(50% + ${wordSideOffset})` }"
              v-text="parts.before"
            ></span>
            <span
              data-rsvp-pivot
              class="relative z-10 text-accent"
              v-text="parts.pivot"
            ></span>
            <span
              class="absolute max-w-[calc(50%-1.5rem)] overflow-hidden text-ellipsis text-left text-ink/55"
              :style="{ left: `calc(50% + ${wordSideOffset})` }"
              v-text="parts.after"
            ></span>
          </div>

          <p class="mt-5 text-[11px] text-ink/35">
            <template v-if="loading">正在准备本章词汇…</template>
            <template v-else-if="paused">已暂停 · 空格继续</template>
            <template v-else>
              空格暂停 · ←/→ 跳词 · Shift+←/→ 跳 15 词 · ↑/↓ 调速 · Esc 退出
            </template>
          </p>
        </div>

        <div class="w-px flex-1 bg-ink/15" aria-hidden="true"></div>
      </div>
    </div>

    <footer class="shrink-0 border-t border-line px-3 pb-5 pt-3 md:px-4 md:pb-7 md:pt-4">
      <div class="mx-auto flex max-w-4xl flex-col gap-2">
        <div class="flex flex-col gap-1 text-xs sm:flex-row sm:items-center sm:justify-between">
          <span class="font-semibold uppercase tracking-wide text-ink/50">章节进度</span>
          <span data-rsvp-progress-label class="tabular-nums text-ink/45">
            {{ progressLabel }}
            <span v-if="remainingLabel"> · {{ remainingLabel }}</span>
          </span>
        </div>

        <div
          ref="progressBar"
          data-rsvp-progress
          class="relative h-2 cursor-pointer rounded-full bg-surface-muted"
          role="slider"
          tabindex="0"
          aria-label="阅读进度"
          :aria-valuenow="Math.round(progressPercent)"
          aria-valuemin="0"
          aria-valuemax="100"
          @pointerdown="onProgressPointerDown"
          @pointermove="onProgressPointerMove"
          @pointerup="onProgressPointerUp"
          @pointercancel="onProgressPointerUp"
        >
          <div
            class="absolute left-0 top-0 h-full rounded-full bg-accent"
            :class="draggingProgress ? '' : 'transition-[width] duration-100'"
            :style="{ width: `${progressPercent}%` }"
          ></div>
          <div
            class="absolute top-1/2 h-4 w-4 -translate-x-1/2 -translate-y-1/2 rounded-full bg-accent shadow-sm"
            :class="draggingProgress ? '' : 'transition-[left] duration-100'"
            :style="{ left: `${progressPercent}%` }"
          ></div>
        </div>

        <div class="mt-1 flex items-center justify-center gap-1 md:gap-2">
          <button
            type="button"
            class="flex items-center gap-0.5 rounded-full px-1.5 py-1.5 text-ink/60 transition hover:bg-surface-muted hover:text-ink"
            aria-label="后退 15 词"
            title="后退 15 词（Shift+←）"
            @click="seek(index - 15)"
          >
            <span class="text-xs font-semibold">15</span>
            <ReaderRsvpIcon name="skip-back" class="h-5 w-5" />
          </button>

          <button
            type="button"
            class="flex h-8 w-8 items-center justify-center rounded-full text-ink/60 transition hover:bg-surface-muted hover:text-ink"
            aria-label="减速"
            title="减速（↑/↓）"
            @click="adjustWpm(-rsvpLimits.step)"
          >
            <ReaderRsvpIcon name="minus" class="h-4 w-4" />
          </button>

          <button
            type="button"
            class="flex h-8 w-8 items-center justify-center rounded-full text-ink/60 transition hover:bg-surface-muted hover:text-ink"
            aria-label="上一个词"
            title="上一个词（←）"
            @click="seek(index - 1)"
          >
            <ReaderRsvpIcon name="chevron-left" class="h-4 w-4" />
          </button>

          <button
            type="button"
            class="flex h-14 w-14 items-center justify-center rounded-full bg-surface-muted text-ink transition hover:bg-surface-muted/80"
            :aria-label="paused ? '继续' : '暂停'"
            :title="paused ? '继续（空格）' : '暂停（空格）'"
            @click="emit('toggle')"
          >
            <ReaderRsvpIcon v-if="paused" name="play" class="h-7 w-7" />
            <ReaderRsvpIcon v-else name="pause" class="h-7 w-7" />
          </button>

          <button
            type="button"
            class="flex h-8 w-8 items-center justify-center rounded-full text-ink/60 transition hover:bg-surface-muted hover:text-ink"
            aria-label="下一个词"
            title="下一个词（→）"
            @click="seek(index + 1)"
          >
            <ReaderRsvpIcon name="chevron-right" class="h-4 w-4" />
          </button>

          <button
            type="button"
            class="flex h-8 w-8 items-center justify-center rounded-full text-ink/60 transition hover:bg-surface-muted hover:text-ink"
            aria-label="加速"
            title="加速（↑/↓）"
            @click="adjustWpm(rsvpLimits.step)"
          >
            <ReaderRsvpIcon name="plus" class="h-4 w-4" />
          </button>

          <button
            type="button"
            class="flex items-center gap-0.5 rounded-full px-1.5 py-1.5 text-ink/60 transition hover:bg-surface-muted hover:text-ink"
            aria-label="前进 15 词"
            title="前进 15 词（Shift+→）"
            @click="seek(index + 15)"
          >
            <ReaderRsvpIcon name="skip-forward" class="h-5 w-5" />
            <span class="text-xs font-semibold">15</span>
          </button>

          <button
            type="button"
            class="flex h-8 w-8 items-center justify-center rounded-full text-ink/60 transition hover:bg-surface-muted hover:text-ink"
            :class="showSettings ? 'bg-surface-muted text-ink' : ''"
            aria-label="快读设置"
            :aria-expanded="showSettings"
            @click="showSettings = !showSettings"
          >
            <ReaderRsvpIcon name="settings" class="h-4 w-4" />
          </button>
        </div>

        <div
          v-if="showSettings"
          class="mt-2 flex flex-wrap items-center justify-center gap-x-6 gap-y-3 text-xs"
        >
          <label class="flex items-center gap-1.5 text-ink/55">
            <span>字号</span>
            <button
              type="button"
              class="flex h-6 w-6 items-center justify-center rounded-full text-ink/60 transition hover:bg-surface-muted hover:text-ink disabled:opacity-30"
              aria-label="减小字号"
              :disabled="fontSize <= readerPreferenceLimits.rsvpFontSize.min"
              @click="changeFontSize(-0.25)"
            >
              <ReaderRsvpIcon name="minus" class="h-3 w-3" />
            </button>
            <span class="min-w-8 text-center tabular-nums text-ink/70">{{ fontSize.toFixed(2) }}</span>
            <button
              type="button"
              class="flex h-6 w-6 items-center justify-center rounded-full text-ink/60 transition hover:bg-surface-muted hover:text-ink disabled:opacity-30"
              aria-label="增大字号"
              :disabled="fontSize >= readerPreferenceLimits.rsvpFontSize.max"
              @click="changeFontSize(0.25)"
            >
              <ReaderRsvpIcon name="plus" class="h-3 w-3" />
            </button>
          </label>

          <label class="flex items-center gap-1.5 text-ink/55">
            <span>标点停顿</span>
            <select
              :value="punctuationPause"
              class="rounded-md border border-line bg-canvas px-1.5 py-1 text-xs text-ink/70"
              aria-label="标点停顿"
              @change="
                emit(
                  'set-punctuation-pause',
                  Number(($event.target as HTMLSelectElement).value),
                )
              "
            >
              <option v-for="pause in PUNCTUATION_OPTIONS" :key="pause" :value="pause">
                {{ pause === 0 ? '关闭' : `${pause}ms` }}
              </option>
            </select>
          </label>

          <button
            type="button"
            class="rounded-md border border-line px-2 py-1 text-ink/55 transition hover:bg-surface-muted hover:text-ink"
            @click="toggleContext"
          >
            上下文 {{ contextOpen ? '开' : '关' }}
          </button>
        </div>
      </div>
    </footer>
  </div>
</template>
