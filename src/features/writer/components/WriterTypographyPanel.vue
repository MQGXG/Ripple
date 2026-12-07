<script setup lang="ts">
import type {
  WriterFontFamily,
  WriterRuleStyle,
  WriterTypography,
} from '@/features/writer/composables/useWriterTypography'

const props = defineProps<{
  modelValue: WriterTypography
  typewriterMode: boolean
  focusMode: boolean
}>()

const emit = defineEmits<{
  'update:modelValue': [value: WriterTypography]
  close: []
  reset: []
  toggleTypewriter: []
  toggleFocus: []
}>()

const FONT_SIZES = [16, 17, 18, 20, 22, 24]
const LINE_HEIGHTS = [1.6, 1.8, 1.9, 2.0, 2.2]
const FONT_FAMILIES: Array<{ value: WriterFontFamily; label: string }> = [
  { value: 'sans', label: '黑体' },
  { value: 'serif', label: '宋体' },
]
const RULE_STYLES: Array<{ value: WriterRuleStyle; label: string }> = [
  { value: 'solid', label: '实线' },
  { value: 'dashed', label: '虚线' },
]

function update<K extends keyof WriterTypography>(key: K, value: WriterTypography[K]) {
  emit('update:modelValue', { ...props.modelValue, [key]: value })
}

function updateNumber(key: 'contentWidth' | 'paragraphSpacing', event: Event) {
  const value = Number((event.target as HTMLInputElement).value)
  if (!Number.isFinite(value)) return
  update(key, value)
}

function segmentClass(active: boolean): string {
  return active
    ? 'bg-surface text-ink shadow-sm'
    : 'text-ink/55 hover:text-ink'
}
</script>

<template>
  <aside
    class="flex w-72 shrink-0 flex-col overflow-y-auto border-l border-line bg-sidebar text-sm text-ink"
    aria-label="排版与视图设置"
  >
    <header class="flex items-center justify-between border-b border-line px-4 py-3">
      <h2 class="text-sm font-semibold">排版与视图</h2>
      <button
        type="button"
        class="rounded px-1.5 text-lg leading-none text-ink/40 transition hover:bg-surface-muted hover:text-ink"
        title="关闭"
        @click="emit('close')"
      >
        ×
      </button>
    </header>

    <section class="border-b border-line px-4 py-4">
      <h3 class="mb-3 text-xs font-medium text-ink/45">正文</h3>

      <div class="mb-3 flex items-center justify-between gap-3">
        <span class="text-ink/60">字体</span>
        <div class="flex rounded-md border border-line bg-canvas p-0.5">
          <button
            v-for="family in FONT_FAMILIES"
            :key="family.value"
            type="button"
            class="rounded px-2.5 py-1 text-xs transition"
            :class="segmentClass(modelValue.fontFamily === family.value)"
            @click="update('fontFamily', family.value)"
          >
            {{ family.label }}
          </button>
        </div>
      </div>

      <label class="mb-3 flex items-center justify-between gap-3">
        <span class="text-ink/60">字号</span>
        <select
          class="rounded border border-line bg-canvas px-2 py-1 text-xs text-ink outline-none"
          :value="modelValue.fontSize"
          @change="update('fontSize', Number(($event.target as HTMLSelectElement).value))"
        >
          <option v-for="size in FONT_SIZES" :key="size" :value="size">{{ size }} px</option>
        </select>
      </label>

      <label class="mb-3 flex items-center justify-between gap-3">
        <span class="text-ink/60">行高</span>
        <select
          class="rounded border border-line bg-canvas px-2 py-1 text-xs text-ink outline-none"
          :value="modelValue.lineHeight"
          @change="update('lineHeight', Number(($event.target as HTMLSelectElement).value))"
        >
          <option v-for="height in LINE_HEIGHTS" :key="height" :value="height">
            {{ height.toFixed(1) }}
          </option>
        </select>
      </label>

      <label class="mb-3 block">
        <span class="flex items-center justify-between text-ink/60">
          <span>行宽</span>
          <span class="text-ink/40">{{ modelValue.contentWidth }} px</span>
        </span>
        <input
          type="range"
          min="520"
          max="1100"
          step="20"
          class="mt-1 w-full accent-[var(--ripple-accent)]"
          :value="modelValue.contentWidth"
          @input="updateNumber('contentWidth', $event)"
        />
      </label>

      <label class="mb-3 block">
        <span class="flex items-center justify-between text-ink/60">
          <span>段间距</span>
          <span class="text-ink/40">{{ modelValue.paragraphSpacing.toFixed(2) }} em</span>
        </span>
        <input
          type="range"
          min="0"
          max="2"
          step="0.25"
          class="mt-1 w-full accent-[var(--ripple-accent)]"
          :value="modelValue.paragraphSpacing"
          @input="updateNumber('paragraphSpacing', $event)"
        />
      </label>

      <label class="flex items-center justify-between gap-3">
        <span class="text-ink/60">首行缩进</span>
        <input
          type="checkbox"
          class="h-4 w-4 accent-[var(--ripple-accent)]"
          :checked="modelValue.firstLineIndent"
          @change="update('firstLineIndent', ($event.target as HTMLInputElement).checked)"
        />
      </label>
    </section>

    <section class="border-b border-line px-4 py-4">
      <h3 class="mb-3 text-xs font-medium text-ink/45">稿纸</h3>

      <label class="mb-3 flex items-center justify-between gap-3">
        <span class="text-ink/60">显示横线</span>
        <input
          type="checkbox"
          class="h-4 w-4 accent-[var(--ripple-accent)]"
          :checked="modelValue.ruledLines"
          @change="update('ruledLines', ($event.target as HTMLInputElement).checked)"
        />
      </label>

      <div class="flex items-center justify-between gap-3" :class="{ 'opacity-40': !modelValue.ruledLines }">
        <span class="text-ink/60">线条</span>
        <div class="flex rounded-md border border-line bg-canvas p-0.5">
          <button
            v-for="style in RULE_STYLES"
            :key="style.value"
            type="button"
            class="rounded px-2.5 py-1 text-xs transition disabled:cursor-not-allowed"
            :class="segmentClass(modelValue.ruleStyle === style.value)"
            :disabled="!modelValue.ruledLines"
            @click="update('ruleStyle', style.value)"
          >
            {{ style.label }}
          </button>
        </div>
      </div>
    </section>

    <section class="px-4 py-4">
      <h3 class="mb-3 text-xs font-medium text-ink/45">视图</h3>

      <button
        type="button"
        class="mb-2 flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
        role="switch"
        :aria-checked="typewriterMode"
        @click="emit('toggleTypewriter')"
      >
        <span class="text-ink/70">打字机模式</span>
        <span
          class="h-4 w-7 rounded-full transition"
          :class="typewriterMode ? 'bg-accent' : 'bg-line'"
        >
          <span
            class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition"
            :class="typewriterMode ? 'translate-x-3.5' : 'translate-x-0.5'"
          />
        </span>
      </button>

      <button
        type="button"
        class="flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
        role="switch"
        :aria-checked="focusMode"
        @click="emit('toggleFocus')"
      >
        <span class="text-ink/70">专注模式</span>
        <span
          class="h-4 w-7 rounded-full transition"
          :class="focusMode ? 'bg-accent' : 'bg-line'"
        >
          <span
            class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition"
            :class="focusMode ? 'translate-x-3.5' : 'translate-x-0.5'"
          />
        </span>
      </button>
    </section>

    <footer class="mt-auto border-t border-line px-4 py-3">
      <button
        type="button"
        class="w-full rounded-md border border-line px-2 py-1.5 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink"
        @click="emit('reset')"
      >
        恢复默认排版
      </button>
    </footer>
  </aside>
</template>
