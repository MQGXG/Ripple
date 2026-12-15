<script setup lang="ts">
import { computed, ref } from 'vue'

import SidebarResizeHandle from '@/components/ui/SidebarResizeHandle.vue'
import { useResizableWidth } from '@/composables/useResizableWidth'
import WriterBackgroundPanel from '@/features/writer/components/WriterBackgroundPanel.vue'
import WriterColorPicker from '@/features/writer/components/WriterColorPicker.vue'
import WriterNavIcon from '@/features/writer/components/WriterNavIcon.vue'
import {
  importedFontFamily,
  WRITER_CONTENT_WIDTH_RANGE,
  writerFontStack,
  type WriterRuleStyle,
  type WriterRuleTone,
  type WriterTypography,
  type WriterCaretTone,
} from '@/features/writer/composables/useWriterTypography'
import {
  writerChromeOpacityLimits,
  writerPaperOpacityLimits,
  type WriterAppearanceMode,
  type WriterViewSettings,
} from '@/features/writer/composables/useWriterViewSettings'
import { findWriterPalette, writerPalettes } from '@/theme/writerPalettes'
import { defaultSidebarColor } from '@/theme/chromeVars'
import type { WriterFeedbackSettings } from '@/features/writer/composables/useWriterFeedbackSettings'
import {
  BUILTIN_SOUND_PRESETS,
  EFFECT_PRESETS,
  customSoundIdOf,
  customSoundPresetId,
  type WriterEffectPreset,
} from '@/features/writer/services/feedback/presets'
import { open } from '@/platform/dialog'
import { writerCaretPalette, writerRulePalette } from '@/theme/writerColors'
import type { WriterFont, WriterSound } from '@/types/app'

export type WriterSettingsTab = 'font' | 'caret' | 'layout' | 'paper' | 'display'

const SETTINGS_MIN_WIDTH = 280
const SETTINGS_MAX_WIDTH = 440
const {
  width: settingsWidth,
  resizing,
  onPointerDown: onResizePointerDown,
  onNudge: onResizeNudge,
} = useResizableWidth({
  storageKey: 'ripple.writer.settings.width',
  defaultWidth: 320,
  min: SETTINGS_MIN_WIDTH,
  max: SETTINGS_MAX_WIDTH,
  side: 'right',
})

const props = defineProps<{
  tab: WriterSettingsTab
  view: WriterViewSettings
  typography: WriterTypography
  fonts: WriterFont[]
  fontsLoading: boolean
  fontsError: string | null
  feedback: WriterFeedbackSettings
  sounds: WriterSound[]
  soundsLoading: boolean
  soundsImporting: boolean
  soundsError: string | null
  typewriterMode: boolean
  focusMode: boolean
  /** 当前跟随的应用外观摘要，由写作页传入。 */
  appearanceSummary?: string
}>()

const emit = defineEmits<{
  'update:tab': [value: WriterSettingsTab]
  'update:view': [value: WriterViewSettings]
  'update:typography': [value: WriterTypography]
  'update:feedback': [value: WriterFeedbackSettings]
  'import-font': [path: string]
  'delete-font': [id: string]
  'import-sound': [path: string]
  'delete-sound': [id: string]
  'preview-sound': []
  'preview-effect': []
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
  { value: 'display', label: '更多' },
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

const APPEARANCE_MODES: Array<{ value: WriterAppearanceMode; label: string }> = [
  { value: 'follow', label: '跟随外观' },
  { value: 'independent', label: '独立配色' },
]

const currentWriterPalette = computed(() => findWriterPalette(props.view.paletteId))
const chromeDefaultColor = computed(() => currentWriterPalette.value.colors.canvas)
const sidebarDefaultColorValue = computed(() =>
  defaultSidebarColor({
    canvas: currentWriterPalette.value.colors.canvas,
    surface: currentWriterPalette.value.colors.surface,
    surfaceMuted: currentWriterPalette.value.colors.surfaceMuted,
    text: currentWriterPalette.value.colors.text,
    accent: currentWriterPalette.value.colors.accent,
    border: currentWriterPalette.value.colors.border,
    onAccent: currentWriterPalette.value.colors.onAccent,
  }),
)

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

function updateView(partial: Partial<WriterViewSettings>) {
  emit('update:view', { ...props.view, ...partial })
}

function appearanceSegmentClass(active: boolean): string {
  return active ? 'bg-accent text-on-accent shadow-sm' : 'text-ink/55 hover:bg-surface-muted hover:text-ink'
}

function paletteCardStyle(id: string) {
  const colors = findWriterPalette(id).colors
  return { backgroundColor: colors.canvas, color: colors.text, borderColor: colors.border }
}

function paletteBars(id: string) {
  const colors = findWriterPalette(id).colors
  return [colors.text, colors.accent, colors.border]
}

function updateViewColor(event: Event, key: 'customPaperColor' | 'customTextColor') {
  updateView({ [key]: (event.target as HTMLInputElement).value })
}

function updateChromeColor(event: Event) {
  updateView({ chromeColor: (event.target as HTMLInputElement).value })
}

function updateSidebarColor(event: Event) {
  updateView({ sidebarColor: (event.target as HTMLInputElement).value })
}

function updateFeedback(partial: Partial<WriterFeedbackSettings>) {
  emit('update:feedback', { ...props.feedback, ...partial })
}

function toggleSound() {
  updateFeedback({ soundEnabled: !props.feedback.soundEnabled })
}

function selectSound(event: Event) {
  updateFeedback({ soundPreset: (event.target as HTMLSelectElement).value })
}

function selectEffect(event: Event) {
  updateFeedback({ effectPreset: (event.target as HTMLSelectElement).value as WriterEffectPreset })
}

async function pickSoundFile() {
  const picked = await open({
    multiple: false,
    directory: false,
    filters: [{ name: '音效文件', extensions: ['wav', 'ogg', 'mp3'] }],
  })

  if (typeof picked === 'string') emit('import-sound', picked)
}

const selectedCustomSound = computed(() => {
  const id = customSoundIdOf(props.feedback.soundPreset)
  return id ? (props.sounds.find((sound) => sound.id === id) ?? null) : null
})

function removeSelectedSound() {
  const sound = selectedCustomSound.value
  if (!sound) return

  if (window.confirm(`删除导入音效「${sound.name}」？删除后会自动切回钢琴音效。`)) {
    emit('delete-sound', sound.id)
  }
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
  if (window.confirm('恢复默认字体、光标、排版、稿纸与码字反馈设置？')) emit('reset')
}
</script>

<template>
  <aside
    class="chrome-scope relative flex shrink-0 flex-col border-l border-line bg-sidebar text-sm text-ink"
    :class="{ 'select-none': resizing }"
    :style="{ width: `${settingsWidth}px`, maxWidth: '100vw' }"
    aria-label="写作设置"
  >
    <header class="flex items-center justify-between border-b border-line px-4 py-3">
      <h2 class="text-sm font-semibold">写作设置</h2>
      <button
        type="button"
        class="flex h-7 w-7 items-center justify-center rounded text-ink/40 transition hover:bg-surface-muted hover:text-ink"
        title="关闭"
        aria-label="关闭写作设置"
        @click="emit('close')"
      >
        <WriterNavIcon name="close" />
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
              class="h-8 w-full rounded border border-line bg-surface px-2 text-xs text-ink focus:border-accent placeholder:text-ink/30"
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
          <h3 class="mb-2 text-xs font-medium text-ink/45">外观</h3>
          <div class="flex rounded-lg border border-line/70 bg-surface/60 p-1">
            <button
              v-for="option in APPEARANCE_MODES"
              :key="option.value"
              type="button"
              class="flex-1 rounded-md px-2 py-1.5 text-xs transition"
              :class="appearanceSegmentClass(view.appearanceMode === option.value)"
              :aria-pressed="view.appearanceMode === option.value"
              @click="updateView({ appearanceMode: option.value })"
            >
              {{ option.label }}
            </button>
          </div>

          <template v-if="view.appearanceMode === 'follow'">
            <p class="mt-2 text-[11px] leading-5 text-ink/50">
              码字台与编辑器跟着设置 · 外观走：{{ appearanceSummary || '当前外观' }}。主题色、浮层、侧边栏与背景图都取这一套。
            </p>
          </template>

          <template v-else>
            <p class="mt-2 text-[11px] leading-5 text-ink/50">
              码字台使用自己的稿纸配色，不受设置 · 外观的主题、皮肤与配色影响。当前：{{ currentWriterPalette.name }}。
            </p>

            <div class="mt-2 grid grid-cols-2 gap-2">
              <button
                v-for="palette in writerPalettes"
                :key="palette.id"
                type="button"
                class="rounded-lg border p-2.5 text-left transition hover:opacity-95"
                :style="paletteCardStyle(palette.id)"
                :class="palette.id === view.paletteId ? 'ring-2 ring-accent' : ''"
                :aria-pressed="palette.id === view.paletteId"
                @click="updateView({ paletteId: palette.id })"
              >
                <span class="flex items-center justify-between gap-1 text-xs font-medium">
                  {{ palette.name }}
                </span>
                <span class="mt-2 flex items-center gap-1">
                  <span
                    v-for="(bar, index) in paletteBars(palette.id)"
                    :key="index"
                    class="h-1.5 flex-1 rounded-full"
                    :style="{ backgroundColor: bar }"
                  ></span>
                </span>
              </button>
            </div>

            <div class="mt-4 border-t border-line pt-3">
              <button
                type="button"
                class="mb-1 flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
                role="switch"
                :aria-checked="view.customPaperEnabled"
                @click="toggleView('customPaperEnabled')"
              >
                <span class="text-ink/70">自定义稿纸底色</span>
                <span
                  class="h-4 w-7 rounded-full transition"
                  :class="switchClass(view.customPaperEnabled)"
                >
                  <span
                    class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition"
                    :class="knobClass(view.customPaperEnabled)"
                  />
                </span>
              </button>
              <template v-if="view.customPaperEnabled">
                <div class="mb-2 flex items-center gap-2 rounded-lg border border-line/70 bg-surface/60 p-2">
                  <input
                    :value="view.customPaperColor"
                    type="color"
                    aria-label="自定义稿纸底色"
                    class="h-8 w-10 cursor-pointer rounded border border-line bg-transparent p-0.5"
                    @input="updateViewColor($event, 'customPaperColor')"
                  />
                  <span class="rounded bg-surface-muted px-1.5 py-0.5 font-mono text-[11px] text-ink/55">
                    {{ view.customPaperColor }}
                  </span>
                </div>
                <div class="mb-1 flex items-center justify-between text-xs">
                  <span class="text-ink/60">纸色浓度</span>
                  <span class="text-ink/45">{{ Math.round(view.customPaperOpacity * 100) }}%</span>
                </div>
                <input
                  type="range"
                  :min="writerPaperOpacityLimits.min * 100"
                  :max="writerPaperOpacityLimits.max * 100"
                  :step="writerPaperOpacityLimits.step * 100"
                  class="h-1.5 w-full cursor-pointer appearance-none rounded-full bg-line accent-accent"
                  :value="Math.round(view.customPaperOpacity * 100)"
                  @input="
                    updateView({
                      customPaperOpacity:
                        Number(($event.target as HTMLInputElement).value) / 100,
                    })
                  "
                />
                <p class="mt-1 text-[11px] leading-5 text-ink/40">
                  浓度越低纸色越淡；背景图浓度在下方「背景图」里单独调整。
                </p>
              </template>
            </div>

            <div class="mt-3 border-t border-line pt-3">
              <button
                type="button"
                class="mb-1 flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
                role="switch"
                :aria-checked="view.customTextEnabled"
                @click="toggleView('customTextEnabled')"
              >
                <span class="text-ink/70">自定义正文色</span>
                <span
                  class="h-4 w-7 rounded-full transition"
                  :class="switchClass(view.customTextEnabled)"
                >
                  <span
                    class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition"
                    :class="knobClass(view.customTextEnabled)"
                  />
                </span>
              </button>
              <div
                v-if="view.customTextEnabled"
                class="mb-2 flex items-center gap-2 rounded-lg border border-line/70 bg-surface/60 p-2"
              >
                <input
                  :value="view.customTextColor"
                  type="color"
                  aria-label="自定义正文色"
                  class="h-8 w-10 cursor-pointer rounded border border-line bg-transparent p-0.5"
                  @input="updateViewColor($event, 'customTextColor')"
                />
                <span class="rounded bg-surface-muted px-1.5 py-0.5 font-mono text-[11px] text-ink/55">
                  {{ view.customTextColor }}
                </span>
              </div>
              <p class="mt-2 text-[11px] leading-5 text-ink/40">
                不开时正文色按纸色自动推导；编辑器、工具栏与状态栏都会用这套配色。
              </p>
            </div>
          </template>
        </section>

        <section v-if="view.appearanceMode === 'independent'" class="mb-5">
          <h3 class="mb-2 text-xs font-medium text-ink/45">浮层与侧栏</h3>

          <div class="mb-1 flex items-center justify-between text-xs">
            <span class="text-ink/60">浮层颜色</span>
            <button
              v-if="view.chromeColor"
              type="button"
              class="text-[11px] text-ink/40 transition hover:text-ink"
              @click="updateView({ chromeColor: null })"
            >
              恢复派生色
            </button>
          </div>
          <div class="mb-2 flex items-center gap-2 rounded-lg border border-line/70 bg-surface/60 p-2">
            <input
              :value="view.chromeColor ?? chromeDefaultColor"
              type="color"
              aria-label="浮层颜色"
              class="h-8 w-10 cursor-pointer rounded border border-line bg-transparent p-0.5"
              @input="updateChromeColor"
            />
            <span class="rounded bg-surface-muted px-1.5 py-0.5 font-mono text-[11px] text-ink/55">
              {{ view.chromeColor ?? '跟随稿纸' }}
            </span>
          </div>
          <div class="mb-1 flex items-center justify-between text-xs">
            <span class="text-ink/60">浮层不透明度</span>
            <span class="text-ink/45">{{ Math.round(view.chromeOpacity * 100) }}%</span>
          </div>
          <input
            type="range"
            :min="writerChromeOpacityLimits.min * 100"
            :max="writerChromeOpacityLimits.max * 100"
            :step="writerChromeOpacityLimits.step * 100"
            class="h-1.5 w-full cursor-pointer appearance-none rounded-full bg-line accent-accent"
            :value="Math.round(view.chromeOpacity * 100)"
            aria-label="浮层不透明度"
            @input="
              updateView({
                chromeOpacity: Number(($event.target as HTMLInputElement).value) / 100,
              })
            "
          />
          <p class="mt-1 text-[11px] leading-5 text-ink/40">
            工具栏、格式浮条与设置抽屉；0% 时只剩文字与边框。
          </p>

          <div class="mt-4 border-t border-line pt-3">
            <div class="mb-1 flex items-center justify-between text-xs">
              <span class="text-ink/60">侧边栏颜色</span>
              <button
                v-if="view.sidebarColor"
                type="button"
                class="text-[11px] text-ink/40 transition hover:text-ink"
                @click="updateView({ sidebarColor: null })"
              >
                恢复派生色
              </button>
            </div>
            <div class="mb-2 flex items-center gap-2 rounded-lg border border-line/70 bg-surface/60 p-2">
              <input
                :value="view.sidebarColor ?? sidebarDefaultColorValue"
                type="color"
                aria-label="侧边栏颜色"
                class="h-8 w-10 cursor-pointer rounded border border-line bg-transparent p-0.5"
                @input="updateSidebarColor"
              />
              <span class="rounded bg-surface-muted px-1.5 py-0.5 font-mono text-[11px] text-ink/55">
                {{ view.sidebarColor ?? '跟随稿纸' }}
              </span>
            </div>
            <div class="mb-1 flex items-center justify-between text-xs">
              <span class="text-ink/60">侧边栏不透明度</span>
              <span class="text-ink/45">{{ Math.round(view.sidebarOpacity * 100) }}%</span>
            </div>
            <input
              type="range"
              :min="writerChromeOpacityLimits.min * 100"
              :max="writerChromeOpacityLimits.max * 100"
              :step="writerChromeOpacityLimits.step * 100"
              class="h-1.5 w-full cursor-pointer appearance-none rounded-full bg-line accent-accent"
              :value="Math.round(view.sidebarOpacity * 100)"
              aria-label="侧边栏不透明度"
              @input="
                updateView({
                  sidebarOpacity: Number(($event.target as HTMLInputElement).value) / 100,
                })
              "
            />
            <p class="mt-1 text-[11px] leading-5 text-ink/40">
              目录侧栏与状态栏；0% 时只剩文字与分隔线。
            </p>
          </div>
        </section>

        <section class="mb-5">
          <h3 class="mb-2 text-xs font-medium text-ink/45">背景图</h3>
          <p v-if="view.appearanceMode === 'follow'" class="text-[11px] leading-5 text-ink/40">
            背景图取设置 · 外观；想用码字台自己的背景图，请把上面的外观切到「独立配色」。
          </p>
          <WriterBackgroundPanel v-else />
        </section>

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
          <h3 class="mb-2 text-xs font-medium text-ink/45">码字反馈</h3>

          <button
            type="button"
            class="mb-1 flex w-full items-center justify-between rounded-md px-2 py-2 text-left transition hover:bg-surface-muted"
            role="switch"
            aria-label="码字音效"
            :aria-checked="feedback.soundEnabled"
            @click="toggleSound"
          >
            <span class="text-ink/70">码字音效</span>
            <span
              class="h-4 w-7 rounded-full transition"
              :class="switchClass(feedback.soundEnabled)"
            >
              <span
                class="mt-0.5 block h-3 w-3 rounded-full bg-surface transition"
                :class="knobClass(feedback.soundEnabled)"
              />
            </span>
          </button>

          <template v-if="feedback.soundEnabled">
            <div class="mb-3 mt-2">
              <div class="mb-1 flex items-center justify-between text-xs">
                <span class="text-ink/60">音效选择</span>
                <button
                  type="button"
                  class="rounded px-1.5 py-0.5 text-[11px] text-accent transition hover:bg-surface-muted"
                  @click="emit('preview-sound')"
                >
                  试听
                </button>
              </div>

              <select
                class="h-8 w-full rounded border border-line bg-surface px-2 text-xs text-ink outline-none"
                :value="feedback.soundPreset"
                aria-label="音效选择"
                @change="selectSound"
              >
                <optgroup label="内置音色">
                  <option
                    v-for="preset in BUILTIN_SOUND_PRESETS"
                    :key="preset.id"
                    :value="preset.id"
                  >
                    {{ preset.label }}
                  </option>
                </optgroup>
                <optgroup v-if="sounds.length > 0" label="导入音效">
                  <option
                    v-for="sound in sounds"
                    :key="sound.id"
                    :value="customSoundPresetId(sound.id)"
                  >
                    {{ sound.name }}
                  </option>
                </optgroup>
              </select>

              <div class="mt-2 flex flex-wrap items-center gap-2">
                <button
                  type="button"
                  class="rounded border border-line px-2 py-1 text-[11px] text-ink/60 transition hover:border-accent/50 hover:text-ink disabled:cursor-not-allowed disabled:opacity-40"
                  :disabled="soundsImporting"
                  @click="pickSoundFile"
                >
                  {{ soundsImporting ? '导入中…' : '导入音效' }}
                </button>
                <button
                  v-if="selectedCustomSound"
                  type="button"
                  class="rounded border border-line px-2 py-1 text-[11px] text-ink/50 transition hover:border-danger/40 hover:text-danger"
                  @click="removeSelectedSound"
                >
                  删除「{{ selectedCustomSound.name }}」
                </button>
              </div>

              <p v-if="soundsError" class="mt-1.5 text-[11px] leading-relaxed text-danger">
                {{ soundsError }}
              </p>
              <p v-else-if="soundsLoading" class="mt-1.5 text-[11px] text-ink/40">
                正在加载导入音效…
              </p>
              <p class="mt-1.5 text-[11px] leading-relaxed text-ink/40">
                支持 WAV / OGG / MP3，单条不超过 15 秒；文件复制到资料库，不会上传。请确认你拥有该音频的使用权。
              </p>
            </div>

            <div class="mb-3">
              <div class="mb-1 flex items-center justify-between text-xs">
                <span class="text-ink/60">音量大小</span>
                <span class="text-ink/45">{{ Math.round(feedback.volume * 100) }}%</span>
              </div>
              <input
                type="range"
                min="0"
                max="100"
                step="5"
                class="h-1.5 w-full cursor-pointer appearance-none rounded-full bg-line accent-accent"
                :value="Math.round(feedback.volume * 100)"
                aria-label="音效音量"
                @input="
                  updateFeedback({
                    volume: Number(($event.target as HTMLInputElement).value) / 100,
                  })
                "
              />
            </div>

            <div class="mb-3">
              <div class="mb-1 flex items-center justify-between text-xs">
                <span class="text-ink/60">播放速度</span>
                <span class="text-ink/45">{{ feedback.playbackRate.toFixed(1) }}x</span>
              </div>
              <input
                type="range"
                min="50"
                max="200"
                step="10"
                class="h-1.5 w-full cursor-pointer appearance-none rounded-full bg-line accent-accent"
                :value="Math.round(feedback.playbackRate * 100)"
                aria-label="音效播放速度"
                @input="
                  updateFeedback({
                    playbackRate: Number(($event.target as HTMLInputElement).value) / 100,
                  })
                "
              />
            </div>
          </template>

          <div class="mt-4">
            <div class="mb-1 flex items-center justify-between text-xs">
              <span class="text-ink/60">码字特效</span>
              <button
                type="button"
                class="rounded px-1.5 py-0.5 text-[11px] text-accent transition hover:bg-surface-muted disabled:cursor-not-allowed disabled:opacity-40"
                :disabled="feedback.effectPreset === 'none'"
                @click="emit('preview-effect')"
              >
                预览
              </button>
            </div>

            <select
              class="h-8 w-full rounded border border-line bg-surface px-2 text-xs text-ink outline-none"
              :value="feedback.effectPreset"
              aria-label="码字特效"
              @change="selectEffect"
            >
              <option v-for="preset in EFFECT_PRESETS" :key="preset.id" :value="preset.id">
                {{ preset.label }}
              </option>
            </select>
          </div>

          <p class="mt-3 text-[11px] leading-relaxed text-ink/40">
            音效与特效只在本机运行，不修改正文、不写入保存历史；系统开启「减少动态效果」时会缩短特效时长，不会完全关闭。
          </p>
        </section>

        <section class="border-t border-line pt-4">
          <h3 class="mb-2 text-xs font-medium text-ink/45">后续</h3>
          <p class="text-[11px] leading-relaxed text-ink/40">
            屏幕常亮、摸鱼提醒、章节拆分与稿费统计暂未接入，不显示不可用的开关。
          </p>
        </section>
      </template>
    </div>

    <SidebarResizeHandle
      side="right"
      :width="settingsWidth"
      :min="SETTINGS_MIN_WIDTH"
      :max="SETTINGS_MAX_WIDTH"
      label="调整写作设置面板宽度"
      @start="onResizePointerDown"
      @nudge="onResizeNudge"
    />
  </aside>
</template>
