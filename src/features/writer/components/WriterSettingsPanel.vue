<script setup lang="ts">
import { computed, ref } from 'vue'

import WriterColorPicker from '@/features/writer/components/WriterColorPicker.vue'
import {
  importedFontFamily,
  WRITER_CONTENT_WIDTH_RANGE,
  writerFontStack,
  type WriterRuleStyle,
  type WriterRuleTone,
  type WriterTypography,
  type WriterCaretTone,
} from '@/features/writer/composables/useWriterTypography'
import type { WriterViewSettings } from '@/features/writer/composables/useWriterViewSettings'
import { open } from '@/platform/dialog'
import { writerCaretPalette, writerRulePalette } from '@/theme/writerColors'
import type { WriterFont } from '@/types/app'

export type WriterSettingsTab = 'font' | 'caret' | 'layout' | 'paper' | 'display'

const props = defineProps<{
  tab: WriterSettingsTab
  view: WriterViewSettings
  typography: WriterTypography
  fonts: WriterFont[]
  fontsLoading: boolean
  fontsError: string | null
  typewriterMode: boolean
  focusMode: boolean
}>()

const emit = defineEmits<{
  'update:tab': [value: WriterSettingsTab]
  'update:view': [value: WriterViewSettings]
  'update:typography': [value: WriterTypography]
  'import-font': [path: string]
  'delete-font': [id: string]
  'toggle-typewriter': []
  'toggle-focus': []
  reset: []
  close: []
}>()

const TABS: Array<{ value: WriterSettingsTab; label: string }> = [
  { value: 'font', label: '字体' },
  { value: 'caret', label: '光标' },
  { value: 'layout', label: '排版' },
  { value: 'paper', label: '稿纸' },
  { value: 'display', label: '显示' },
]

const BUILTIN_FONTS = [
  { value: 'sans', label: '黑体（默认）', stack: writerFontStack('sans') },
  { value: 'serif', label: '宋体', stack: writerFontStack('serif') },
  { value: 'kai', label: '楷体', stack: writerFontStack('kai') },
]

const RULE_STYLES: Array<{
  value: WriterRuleStyle
  label: string
  image: string
  size: string
}> = [
  {
    value: 'solid',
    label: '实线',
    image: 'linear-gradient(currentColor, currentColor)',
    size: '100% 1px',
  },
  {
    value: 'long-dash',
    label: '长虚线',
    image:
      'repeating-linear-gradient(to right, currentColor 0 8px, transparent 8px 12px)',
    size: '100% 2px',
  },
  {
    value: 'short-dash',
    label: '短虚线',
    image:
      'repeating-linear-gradient(to right, currentColor 0 4px, transparent 4px 7px)',
    size: '100% 2px',
  },
  {
    value: 'double',
    label: '双线',
    image:
      'repeating-linear-gradient(to bottom, currentColor 0 1px, transparent 1px 4px)',
    size: '100% 100%',
  },
]

const RULE_TONES: Array<{ value: WriterRuleTone; label: string; className: string }> = [
  { value: 'border', label: '边框色', className: 'bg-line' },
  { value: 'accent', label: '强调色', className: 'bg-accent' },
  { value: 'muted', label: '柔和色', className: 'bg-surface-muted border border-line' },
  { value: 'ink', label: '墨色', className: 'bg-ink/40' },
]

const CARET_TONES: Array<{ value: WriterCaretTone; label: string }> = [
  { value: 'accent', label: '强调色' },
  { value: 'ink', label: '正文色' },
  { value: 'custom', label: '自定义' },
]

const importedFontCount = computed(() => props.fonts.length)

const fontQuery = ref('')

const filteredFonts = computed(() => {
  const keyword = fontQuery.value.trim().toLowerCase()
  if (!keyword) return props.fonts
  return props.fonts.filter((font) => font.name.toLowerCase().includes(keyword))
})

function updatePartial(partial: Partial<WriterTypography>) {
  emit('update:typography', { ...props.typography, ...partial })
}

function toggleView(key: keyof WriterViewSettings) {
  emit('update:view', { ...props.view, [key]: !props.view[key] })
}

function switchClass(active: boolean): string {
  return active ? 'bg-accent' : 'bg-line'
}

function knobClass(active: boolean): string {
  return active ? 'translate-x-3.5' : 'translate-x-0.5'
}

function fontPreview(font: WriterFont): string {
  return `'${importedFontFamily(font.id)}', system-ui, sans-serif`
}

async function pickFontFile() {
  const picked = await open({
    multiple: false,
    directory: false,
    filters: [{ name: '字体文件', extensions: ['ttf', 'otf'] }],
  })

  if (typeof picked === 'string') emit('import-font', picked)
}

function removeFont(font: WriterFont) {
  if (window.confirm(`删除导入字体「${font.name}」？正在使用该字体的章节会回退到默认字体。`)) {
    emit('delete-font', font.id)
  }
}

function selectFont(value: string) {
  updatePartial({ fontFamily: value })
}

function resetAll() {
  if (window.confirm('恢复默认字体、光标、排版与稿纸设置？')) emit('reset')
}
</script>

<template>
  <aside
    class="flex w-80 shrink-0 flex-col border-l border-line bg-sidebar text-sm text-ink"
    aria-label="写作设置"
  >
    <header class="flex items-center justify-between border-b border-line px-4 py-3">
      <h2 class="text-sm font-semibold">写作设置</h2>
      <button
        type="button"
        class="rounded px-1.5 text-lg leading-none text-ink/40 transition hover:bg-surface-muted hover:text-ink"
        title="关闭"
        @click="emit('close')"
      >
        ×
      </button>
    </header>

    <div class="flex shrink-0 border-b border-line px-2">
      <button
        v-for="item in TABS"
        :key="item.value"
        type="button"
        class="relative flex-1 px-1 py-2 text-xs transition"
        :class="tab === item.value ? 'text-ink' : 'text-ink/45 hover:text-ink/75'"
        @click="emit('update:tab', item.value)"
      >
        {{ item.label }}
        <span
          v-if="tab === item.value"
          class="absolute inset-x-2 -bottom-px h-px bg-accent"
        />
      </button>
    </div>

    <div class="min-h-0 flex-1 overflow-y-auto px-4 py-4">
      <!-- 字体 -->
      <template v-if="tab === 'font'">
        <section class="mb-5">
          <h3 class="mb-2 text-xs font-medium text-ink/45">字体</h3>

          <button
            v-for="font in BUILTIN_FONTS"
            :key="font.value"
            type="button"
            class="mb-1.5 flex w-full items-center justify-between rounded-md border px-3 py-2 text-left transition"
            :class="
              typography.fontFamily === font.value
                ? 'border-accent/60 bg-surface-muted'
                : 'border-line hover:bg-surface-muted'
            "
            @click="selectFont(font.value)"
          >
            <span :style="{ fontFamily: font.stack }">{{ font.label }}</span>
            <span v-if="typography.fontFamily === font.value" class="text-xs text-accent">✓</span>
          </button>

          <div v-if="fonts.length > 0" class="mb-2">
            <input
              v-model="fontQuery"
              type="search"
              class="h-8 w-full rounded border border-line bg-surface px-2 text-xs text-ink outline-none placeholder:text-ink/30"
              placeholder="搜索导入字体"
              aria-label="搜索导入字体"
            />
          </div>

          <div v-if="filteredFonts.length > 0" class="max-h-64 overflow-y-auto pr-1">
            <button
              v-for="font in filteredFonts"
              :key="font.id"
              type="button"
              class="mb-1.5 flex w-full items-center justify-between gap-2 rounded-md border px-3 py-2 text-left transition"
              :class="
                typography.fontFamily === `imported:${font.id}`
                  ? 'border-accent/60 bg-surface-muted'
                  : 'border-line hover:bg-surface-muted'
              "
              @click="selectFont(`imported:${font.id}`)"
            >
              <span class="min-w-0 truncate" :style="{ fontFamily: fontPreview(font) }">
                {{ font.name }}
              </span>
              <span class="flex shrink-0 items-center gap-1">
                <span
                  v-if="typography.fontFamily === `imported:${font.id}`"
                  class="text-xs text-accent"
                >
                  ✓
                </span>
                <span
                  class="rounded px-1 text-xs text-ink/35 transition hover:bg-danger-soft hover:text-danger"
                  title="删除字体"
                  role="button"
                  @click.stop="removeFont(font)"
                >
                  ×
                </span>
              </span>
            </button>
          </div>

          <p
            v-else-if="fonts.length > 0"
            class="mb-2 rounded border border-dashed border-line px-3 py-2 text-xs text-ink/40"
          >
            没有匹配的字体
          </p>

          <button
            type="button"
            class="mt-1 flex w-full items-center justify-between rounded-md border border-dashed border-line px-3 py-2 text-left text-ink/55 transition hover:border-accent/50 hover:text-ink disabled:cursor-not-allowed disabled:opacity-40"
            :disabled="fontsLoading"
            @click="pickFontFile"
          >
            <span>导入字体</span>
            <span v-if="importedFontCount > 0" class="text-xs text-ink/40">
              已导入 {{ importedFontCount }} 个
            </span>
          </button>

          <p v-if="fontsError" class="mt-2 text-xs text-danger">{{ fontsError }}</p>
          <p class="mt-2 text-[11px] leading-relaxed text-ink/35">
            支持 TTF / OTF，不限数量和大小（按磁盘可用空间校验）。字体只保存在本机，不会写入文档或备份。
          </p>
        </section>

        <section class="mb-5 border-t border-line pt-4">
          <button
            type="button"
            class="mb-3 flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
            role="switch"
            :aria-checked="typography.fontBold"
            @click="updatePartial({ fontBold: !typography.fontBold })"
          >
            <span class="text-ink/70">字体加粗</span>
            <span class="h-4 w-7 rounded-full transition" :class="switchClass(typography.fontBold)">
              <span
                class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition"
                :class="knobClass(typography.fontBold)"
              />
            </span>
          </button>

          <div class="mb-4">
            <div class="mb-1 flex items-center justify-between text-xs">
              <span class="text-ink/60">字号</span>
              <span class="text-ink/45">{{ typography.fontSize }} px</span>
            </div>
            <input
              type="range"
              min="14"
              max="28"
              step="1"
              class="h-1.5 w-full cursor-pointer appearance-none rounded-full bg-line accent-accent"
              :value="typography.fontSize"
              @input="
                updatePartial({
                  fontSize: Number(($event.target as HTMLInputElement).value),
                })
              "
            />
          </div>

          <div class="mb-4">
            <div class="mb-1 flex items-center justify-between text-xs">
              <span class="text-ink/60">行间距</span>
              <span class="text-ink/45">{{ typography.lineHeight.toFixed(1) }}</span>
            </div>
            <input
              type="range"
              min="1.4"
              max="2.4"
              step="0.1"
              class="h-1.5 w-full cursor-pointer appearance-none rounded-full bg-line accent-accent"
              :value="typography.lineHeight"
              @input="
                updatePartial({
                  lineHeight: Number(($event.target as HTMLInputElement).value),
                })
              "
            />
          </div>

          <div>
            <div class="mb-1 flex items-center justify-between text-xs">
              <span class="text-ink/60">字间距</span>
              <span class="text-ink/45">{{ typography.letterSpacing.toFixed(2) }} em</span>
            </div>
            <input
              type="range"
              min="0"
              max="0.3"
              step="0.01"
              class="h-1.5 w-full cursor-pointer appearance-none rounded-full bg-line accent-accent"
              :value="typography.letterSpacing"
              @input="
                updatePartial({
                  letterSpacing: Number(($event.target as HTMLInputElement).value),
                })
              "
            />
          </div>
        </section>
      </template>

      <!-- 光标 -->
      <template v-else-if="tab === 'caret'">
        <section class="mb-5">
          <h3 class="mb-2 text-xs font-medium text-ink/45">光标颜色</h3>

          <div class="flex items-center gap-2">
            <button
              v-for="tone in CARET_TONES.filter((item) => item.value !== 'custom')"
              :key="tone.value"
              type="button"
              class="flex-1 rounded-md border px-2 py-2 text-xs transition"
              :class="
                typography.caretTone === tone.value
                  ? 'border-accent/60 bg-surface-muted text-ink'
                  : 'border-line text-ink/55 hover:bg-surface-muted'
              "
              @click="updatePartial({ caretTone: tone.value })"
            >
              {{ tone.label }}
            </button>

            <div
              class="flex flex-1 items-center justify-center gap-1.5 rounded-md border px-2 py-1.5"
              :class="
                typography.caretTone === 'custom'
                  ? 'border-accent/60 bg-surface-muted'
                  : 'border-line'
              "
            >
              <span class="text-xs text-ink/55">自定义</span>
              <WriterColorPicker
                :model-value="typography.caretColor"
                :presets="writerCaretPalette"
                :selected="typography.caretTone === 'custom'"
                label="自定义光标颜色"
                @update:model-value="
                  (value) => updatePartial({ caretTone: 'custom', caretColor: value })
                "
              />
            </div>
          </div>
        </section>

        <section class="border-t border-line pt-4">
          <h3 class="mb-2 text-xs font-medium text-ink/45">说明</h3>
          <p class="text-[11px] leading-relaxed text-ink/40">
            光标颜色只影响编辑区插入位置。光标粗细与闪烁频率由系统输入法和 WebView
            控制，暂不提供无效开关；后续接入自绘光标后再开放。
          </p>
        </section>
      </template>

      <!-- 排版 -->
      <template v-else-if="tab === 'layout'">
        <section class="mb-5">
          <h3 class="mb-2 text-xs font-medium text-ink/45">版心</h3>

          <div class="mb-4">
            <div class="mb-1 flex items-center justify-between text-xs">
              <span class="text-ink/60">正文宽度</span>
              <span class="text-ink/45">{{ typography.contentWidth }} px</span>
            </div>
            <input
              type="range"
              :min="WRITER_CONTENT_WIDTH_RANGE[0]"
              :max="WRITER_CONTENT_WIDTH_RANGE[1]"
              step="20"
              class="h-1.5 w-full cursor-pointer appearance-none rounded-full bg-line accent-accent"
              :value="typography.contentWidth"
              @input="
                updatePartial({
                  contentWidth: Number(($event.target as HTMLInputElement).value),
                })
              "
            />
            <p class="mt-1 text-[10px] leading-relaxed text-ink/35">
              设置大于窗口宽度时自动铺满，左右保留最小边距。
            </p>
          </div>

          <div class="mb-3 flex items-center justify-between gap-2">
            <span class="text-ink/60">段间距</span>
            <div class="flex rounded-md border border-line bg-canvas p-0.5">
              <button
                type="button"
                class="rounded px-2 py-1 text-xs transition"
                :class="
                  typography.paragraphSpacing === 0
                    ? 'bg-surface text-ink'
                    : 'text-ink/55 hover:text-ink'
                "
                @click="updatePartial({ paragraphSpacing: 0 })"
              >
                无
              </button>
              <button
                type="button"
                class="rounded px-2 py-1 text-xs transition"
                :class="
                  typography.paragraphSpacing === 1
                    ? 'bg-surface text-ink'
                    : 'text-ink/55 hover:text-ink'
                "
                @click="updatePartial({ paragraphSpacing: 1 })"
              >
                空一行
              </button>
            </div>
          </div>

          <button
            type="button"
            class="flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
            role="switch"
            :aria-checked="typography.firstLineIndent"
            @click="updatePartial({ firstLineIndent: !typography.firstLineIndent })"
          >
            <span class="text-ink/70">首行缩进 2 字符</span>
            <span
              class="h-4 w-7 rounded-full transition"
              :class="switchClass(typography.firstLineIndent)"
            >
              <span
                class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition"
                :class="knobClass(typography.firstLineIndent)"
              />
            </span>
          </button>
        </section>

        <section class="mb-5 border-t border-line pt-4">
          <h3 class="mb-2 text-xs font-medium text-ink/45">写作模式</h3>

          <button
            type="button"
            class="mb-1 flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
            role="switch"
            :aria-checked="typewriterMode"
            @click="emit('toggle-typewriter')"
          >
            <span class="text-ink/70">打字机模式</span>
            <span class="h-4 w-7 rounded-full transition" :class="switchClass(typewriterMode)">
              <span
                class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition"
                :class="knobClass(typewriterMode)"
              />
            </span>
          </button>

          <button
            type="button"
            class="flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
            role="switch"
            :aria-checked="focusMode"
            @click="emit('toggle-focus')"
          >
            <span class="text-ink/70">专心模式</span>
            <span class="h-4 w-7 rounded-full transition" :class="switchClass(focusMode)">
              <span
                class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition"
                :class="knobClass(focusMode)"
              />
            </span>
          </button>
        </section>

        <section class="border-t border-line pt-4">
          <button
            type="button"
            class="w-full rounded-md border border-line px-3 py-2 text-xs text-ink/60 transition hover:border-accent/50 hover:text-ink"
            @click="resetAll"
          >
            恢复默认设置
          </button>
        </section>
      </template>

      <!-- 稿纸 -->
      <template v-else-if="tab === 'paper'">
        <section class="mb-5">
          <h3 class="mb-2 text-xs font-medium text-ink/45">网格线</h3>

          <button
            type="button"
            class="mb-4 flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
            role="switch"
            :aria-checked="typography.ruledLines"
            @click="updatePartial({ ruledLines: !typography.ruledLines })"
          >
            <span class="text-ink/70">显示网格线</span>
            <span class="h-4 w-7 rounded-full transition" :class="switchClass(typography.ruledLines)">
              <span
                class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition"
                :class="knobClass(typography.ruledLines)"
              />
            </span>
          </button>

          <div class="mb-4">
            <span class="mb-2 block text-xs text-ink/60">线条类型</span>
            <div class="grid grid-cols-4 gap-1.5">
              <button
                v-for="style in RULE_STYLES"
                :key="style.value"
                type="button"
                class="flex flex-col items-center gap-1.5 rounded-md border px-1 py-2 transition disabled:cursor-not-allowed disabled:opacity-40"
                :class="
                  typography.ruleStyle === style.value
                    ? 'border-accent/60 bg-surface-muted'
                    : 'border-line hover:bg-surface-muted'
                "
                :disabled="!typography.ruledLines"
                @click="updatePartial({ ruleStyle: style.value })"
              >
                <span
                  class="block h-3 w-full text-ink/45"
                  :style="{
                    backgroundImage: style.image,
                    backgroundSize: style.size,
                    backgroundRepeat: 'no-repeat',
                    backgroundPosition: 'center',
                  }"
                />
                <span class="text-[11px] text-ink/55">{{ style.label }}</span>
              </button>
            </div>
          </div>

          <div class="mb-4 flex items-center justify-between gap-2">
            <span class="text-ink/60">线条加粗</span>
            <div class="flex rounded-md border border-line bg-canvas p-0.5">
              <button
                type="button"
                class="rounded px-2 py-1 text-xs transition"
                :class="
                  typography.ruleThickness === 1
                    ? 'bg-surface text-ink'
                    : 'text-ink/55 hover:text-ink'
                "
                @click="updatePartial({ ruleThickness: 1 })"
              >
                普通
              </button>
              <button
                type="button"
                class="rounded px-2 py-1 text-xs transition"
                :class="
                  typography.ruleThickness === 2
                    ? 'bg-surface text-ink'
                    : 'text-ink/55 hover:text-ink'
                "
                @click="updatePartial({ ruleThickness: 2 })"
              >
                加粗
              </button>
            </div>
          </div>

          <div class="mb-3">
            <span class="mb-2 block text-xs text-ink/60">线条颜色</span>
            <div class="flex flex-wrap items-center gap-2">
              <button
                v-for="tone in RULE_TONES"
                :key="tone.value"
                type="button"
                class="h-5 w-5 rounded-full ring-offset-2 ring-offset-sidebar transition"
                :class="[
                  tone.className,
                  typography.ruleTone === tone.value ? 'ring-2 ring-accent' : '',
                ]"
                :title="tone.label"
                :aria-label="tone.label"
                @click="updatePartial({ ruleTone: tone.value })"
              />

              <WriterColorPicker
                :model-value="typography.ruleColor"
                :alpha="typography.ruleOpacity"
                :presets="writerRulePalette"
                :selected="typography.ruleTone === 'custom'"
                label="自定义线条颜色"
                @update:model-value="
                  (value) => updatePartial({ ruleTone: 'custom', ruleColor: value })
                "
                @update:alpha="(value) => updatePartial({ ruleOpacity: value })"
              />
            </div>
          </div>

          <div class="mb-4">
            <div class="mb-1 flex items-center justify-between text-xs">
              <span class="text-ink/60">线条透明度</span>
              <span class="text-ink/45">{{ Math.round(typography.ruleOpacity * 100) }}%</span>
            </div>
            <input
              type="range"
              min="10"
              max="100"
              step="5"
              class="h-1.5 w-full cursor-pointer appearance-none rounded-full bg-line accent-accent"
              :value="Math.round(typography.ruleOpacity * 100)"
              @input="
                updatePartial({
                  ruleOpacity: Number(($event.target as HTMLInputElement).value) / 100,
                })
              "
            />
          </div>

          <button
            type="button"
            class="flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
            role="switch"
            :aria-checked="typography.ruleNearText"
            @click="updatePartial({ ruleNearText: !typography.ruleNearText })"
          >
            <span class="text-ink/70">靠近文字底部</span>
            <span
              class="h-4 w-7 rounded-full transition"
              :class="switchClass(typography.ruleNearText)"
            >
              <span
                class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition"
                :class="knobClass(typography.ruleNearText)"
              />
            </span>
          </button>
        </section>

        <section class="border-t border-line pt-4">
          <p class="text-[11px] leading-relaxed text-ink/40">
            网格跟随行高与字号生成，修改字体、字号或行距时间距会同步变化。颜色会叠加在纸张与皮肤之上，保持低透明度以免压过正文。
          </p>
        </section>
      </template>

      <!-- 显示 -->
      <template v-else>
        <section class="mb-5">
          <h3 class="mb-2 text-xs font-medium text-ink/45">状态栏</h3>

          <button
            type="button"
            class="mb-1 flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
            role="switch"
            :aria-checked="view.showSystemTime"
            @click="toggleView('showSystemTime')"
          >
            <span class="text-ink/70">显示系统时间</span>
            <span class="h-4 w-7 rounded-full transition" :class="switchClass(view.showSystemTime)">
              <span
                class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition"
                :class="knobClass(view.showSystemTime)"
              />
            </span>
          </button>

          <button
            type="button"
            class="mb-1 flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
            role="switch"
            :aria-checked="view.hideStatusBar"
            @click="toggleView('hideStatusBar')"
          >
            <span class="text-ink/70">隐藏底部信息栏</span>
            <span class="h-4 w-7 rounded-full transition" :class="switchClass(view.hideStatusBar)">
              <span
                class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition"
                :class="knobClass(view.hideStatusBar)"
              />
            </span>
          </button>

          <button
            type="button"
            class="mb-1 flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
            role="switch"
            :aria-checked="view.showWordSpeed"
            @click="toggleView('showWordSpeed')"
          >
            <span class="text-ink/70">实时码字速度</span>
            <span class="h-4 w-7 rounded-full transition" :class="switchClass(view.showWordSpeed)">
              <span
                class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition"
                :class="knobClass(view.showWordSpeed)"
              />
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
            <span
              class="h-4 w-7 rounded-full transition"
              :class="switchClass(view.autoLocateDocument)"
            >
              <span
                class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition"
                :class="knobClass(view.autoLocateDocument)"
              />
            </span>
          </button>
        </section>

        <section class="border-t border-line pt-4">
          <h3 class="mb-2 text-xs font-medium text-ink/45">后续</h3>
          <p class="text-[11px] leading-relaxed text-ink/40">
            码字音效、屏幕常亮、摸鱼提醒、章节拆分与稿费统计暂未接入，不显示不可用的开关。
          </p>
        </section>
      </template>
    </div>
  </aside>
</template>
