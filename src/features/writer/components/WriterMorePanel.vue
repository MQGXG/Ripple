<script setup lang="ts">
import type { WriterTypography, WriterRuleTone } from '@/features/writer/composables/useWriterTypography'
import type { WriterViewSettings } from '@/features/writer/composables/useWriterViewSettings'

const props = defineProps<{
  view: WriterViewSettings
  typography: WriterTypography
}>()

const emit = defineEmits<{
  'update:view': [value: WriterViewSettings]
  'update:typography': [value: WriterTypography]
  close: []
}>()

const RULE_TONES: Array<{ value: WriterRuleTone; label: string; className: string }> = [
  { value: 'border', label: '边框色', className: 'bg-line' },
  { value: 'accent', label: '强调色', className: 'bg-accent' },
  { value: 'muted', label: '柔和色', className: 'bg-surface-muted border border-line' },
  { value: 'ink', label: '墨色', className: 'bg-ink/20' },
]

const RULE_STYLES = [
  { value: 'solid' as const, label: '实线' },
  { value: 'dashed' as const, label: '虚线' },
]

function toggleView(key: keyof WriterViewSettings) {
  emit('update:view', { ...props.view, [key]: !props.view[key] })
}

function updateTypography<K extends keyof WriterTypography>(
  key: K,
  value: WriterTypography[K],
) {
  emit('update:typography', { ...props.typography, [key]: value })
}

function switchClass(active: boolean): string {
  return active ? 'bg-accent' : 'bg-line'
}

function knobClass(active: boolean): string {
  return active ? 'translate-x-3.5' : 'translate-x-0.5'
}
</script>

<template>
  <aside
    class="flex w-72 shrink-0 flex-col overflow-y-auto border-l border-line bg-sidebar text-sm text-ink"
    aria-label="写作设置"
  >
    <header class="flex items-center justify-between border-b border-line px-4 py-3">
      <h2 class="text-sm font-semibold">更多</h2>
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
      <h3 class="mb-3 text-xs font-medium text-ink/45">显示</h3>

      <button
        type="button"
        class="mb-2 flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
        role="switch"
        :aria-checked="view.showSystemTime"
        @click="toggleView('showSystemTime')"
      >
        <span class="text-ink/70">显示系统时间</span>
        <span class="h-4 w-7 rounded-full transition" :class="switchClass(view.showSystemTime)">
          <span class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition" :class="knobClass(view.showSystemTime)" />
        </span>
      </button>

      <button
        type="button"
        class="mb-2 flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
        role="switch"
        :aria-checked="view.hideStatusBar"
        @click="toggleView('hideStatusBar')"
      >
        <span class="text-ink/70">隐藏底部信息栏</span>
        <span class="h-4 w-7 rounded-full transition" :class="switchClass(view.hideStatusBar)">
          <span class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition" :class="knobClass(view.hideStatusBar)" />
        </span>
      </button>

      <button
        type="button"
        class="mb-2 flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
        role="switch"
        :aria-checked="view.showWordSpeed"
        @click="toggleView('showWordSpeed')"
      >
        <span class="text-ink/70">实时码字速度</span>
        <span class="h-4 w-7 rounded-full transition" :class="switchClass(view.showWordSpeed)">
          <span class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition" :class="knobClass(view.showWordSpeed)" />
        </span>
      </button>

      <button
        type="button"
        class="flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
        role="switch"
        :aria-checked="view.autoLocateDocument"
        @click="toggleView('autoLocateDocument')"
      >
        <span class="text-ink/70">书籍目录自动定位</span>
        <span class="h-4 w-7 rounded-full transition" :class="switchClass(view.autoLocateDocument)">
          <span class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition" :class="knobClass(view.autoLocateDocument)" />
        </span>
      </button>
    </section>

    <section class="border-b border-line px-4 py-4">
      <h3 class="mb-3 text-xs font-medium text-ink/45">稿纸</h3>

      <button
        type="button"
        class="mb-3 flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
        role="switch"
        :aria-checked="typography.ruledLines"
        @click="updateTypography('ruledLines', !typography.ruledLines)"
      >
        <span class="text-ink/70">显示网格线</span>
        <span class="h-4 w-7 rounded-full transition" :class="switchClass(typography.ruledLines)">
          <span class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition" :class="knobClass(typography.ruledLines)" />
        </span>
      </button>

      <div class="mb-3 flex items-center justify-between gap-2">
        <span class="text-ink/60">线条类型</span>
        <div class="flex rounded-md border border-line bg-canvas p-0.5">
          <button
            v-for="style in RULE_STYLES"
            :key="style.value"
            type="button"
            class="rounded px-2 py-1 text-xs transition"
            :class="
              typography.ruleStyle === style.value
                ? 'bg-surface text-ink'
                : 'text-ink/55 hover:text-ink'
            "
            :disabled="!typography.ruledLines"
            @click="updateTypography('ruleStyle', style.value)"
          >
            {{ style.label }}
          </button>
        </div>
      </div>

      <div class="mb-3 flex items-center justify-between gap-2">
        <span class="text-ink/60">线条加粗</span>
        <div class="flex rounded-md border border-line bg-canvas p-0.5">
          <button
            type="button"
            class="rounded px-2 py-1 text-xs transition"
            :class="typography.ruleThickness === 1 ? 'bg-surface text-ink' : 'text-ink/55 hover:text-ink'"
            @click="updateTypography('ruleThickness', 1)"
          >
            普通
          </button>
          <button
            type="button"
            class="rounded px-2 py-1 text-xs transition"
            :class="typography.ruleThickness === 2 ? 'bg-surface text-ink' : 'text-ink/55 hover:text-ink'"
            @click="updateTypography('ruleThickness', 2)"
          >
            加粗
          </button>
        </div>
      </div>

      <div class="flex items-center justify-between gap-2">
        <span class="text-ink/60">线条颜色</span>
        <div class="flex items-center gap-1.5">
          <button
            v-for="tone in RULE_TONES"
            :key="tone.value"
            type="button"
            class="h-4 w-4 rounded-full ring-offset-2 ring-offset-sidebar transition"
            :class="[tone.className, typography.ruleTone === tone.value ? 'ring-2 ring-accent' : '']"
            :title="tone.label"
            :aria-label="tone.label"
            @click="updateTypography('ruleTone', tone.value)"
          />
        </div>
      </div>
    </section>

    <section class="px-4 py-4">
      <h3 class="mb-2 text-xs font-medium text-ink/45">后续</h3>
      <p class="text-xs leading-relaxed text-ink/40">
        码字音效、屏幕常亮、摸鱼提醒、章节拆分与稿费统计暂未接入；不显示不可用的开关。
      </p>
    </section>
  </aside>
</template>
