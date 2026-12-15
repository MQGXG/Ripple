<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import Button from '@/components/ui/Button.vue'
import SidebarResizeHandle from '@/components/ui/SidebarResizeHandle.vue'
import { useResizableWidth } from '@/composables/useResizableWidth'
import ReaderBackgroundPanel from '@/features/reader/components/ReaderBackgroundPanel.vue'
import ReaderIcon from '@/features/reader/components/ReaderIcon.vue'
import ReaderSettingRange from '@/features/reader/components/ReaderSettingRange.vue'
import ReaderSettingSwitch from '@/features/reader/components/ReaderSettingSwitch.vue'
import ReaderSettingsSection from '@/features/reader/components/ReaderSettingsSection.vue'
import type { ReaderIconName } from '@/features/reader/components/readerIconTypes'
import {
  readerPreferenceLimits,
  type ReaderAppearanceMode,
  type ReaderAppearanceSide,
  type ReaderPreferences,
} from '@/features/reader/services/readerPreferences'
import {
  readerSelectionActions,
  type ReaderSelectionAction,
} from '@/features/reader/services/selectionToolbar'
import { readerFontStack } from '@/features/reader/services/readerStyles'
import { defaultSidebarColor } from '@/theme/chromeVars'
import {
  readerPalettes,
  resolveReaderPalette,
  type ReaderPaletteThemeSide,
} from '@/theme/readerPalettes'

const props = defineProps<{
  modelValue: ReaderPreferences
  themeSide: ReaderPaletteThemeSide
  canEditChapterRules?: boolean
  /** 当前阅读模式；用于只对 EPUB 显示翻页布局设置。 */
  mode?: 'epub' | 'text' | 'pdf' | null
}>()

const emit = defineEmits<{
  'update:modelValue': [value: ReaderPreferences]
  close: []
  reset: []
  'open-chapter-rules': []
}>()

const SETTINGS_MIN_WIDTH = 280
const SETTINGS_MAX_WIDTH = 480
const {
  width: settingsWidth,
  resizing,
  onPointerDown: onResizePointerDown,
  onNudge: onResizeNudge,
} = useResizableWidth({
  storageKey: 'ripple.reader.settings.width',
  defaultWidth: 336,
  min: SETTINGS_MIN_WIDTH,
  max: SETTINGS_MAX_WIDTH,
  side: 'right',
})

type ReaderSettingsTab = 'typography' | 'font' | 'reading' | 'color' | 'background'

const TABS: Array<{ value: ReaderSettingsTab; label: string; icon: ReaderIconName }> = [
  { value: 'typography', label: '排版', icon: 'layout' },
  { value: 'font', label: '字体', icon: 'font' },
  { value: 'reading', label: '阅读', icon: 'book' },
  { value: 'color', label: '配色', icon: 'palette' },
  { value: 'background', label: '背景', icon: 'image' },
]

const tab = ref<ReaderSettingsTab>('typography')
const scrollRef = ref<HTMLElement | null>(null)

const appearanceModeOptions: Array<{
  value: ReaderAppearanceMode
  label: string
  icon: ReaderIconName
}> = [
  { value: 'follow', label: '跟随外观', icon: 'settings' },
  { value: 'independent', label: '独立', icon: 'palette' },
]

const appearanceSideOptions: Array<{
  value: ReaderAppearanceSide
  label: string
  icon: ReaderIconName
}> = [
  { value: 'light', label: '浅色', icon: 'sun' },
  { value: 'dark', label: '深色', icon: 'moon' },
]

const fontOptions = [
  { value: 'sans', label: '系统黑体' },
  { value: 'serif', label: '宋体' },
  { value: 'mono', label: '等宽' },
] as const

const fontWeightOptions = [
  { value: 400, label: '常规' },
  { value: 500, label: '中等' },
  { value: 600, label: '半粗' },
] as const

const alignOptions: Array<{
  value: 'left' | 'justify'
  label: string
  icon: ReaderIconName
}> = [
  { value: 'left', label: '左对齐', icon: 'align-left' },
  { value: 'justify', label: '两端对齐', icon: 'align-justify' },
]

const behaviorToggles = [
  { key: 'hideScrollbar', label: '隐藏滚动条' },
  { key: 'autoHideCursor', label: '自动隐藏光标' },
  { key: 'reverseWheel', label: '反转鼠标滚轮' },
  { key: 'autoNextChapter', label: '滚动到章末续章' },
  { key: 'copyWithCitation', label: '复制时附带引用来源' },
] as const

const selectionActionIcons: Record<ReaderSelectionAction, ReaderIconName> = {
  copy: 'copy',
  search: 'search',
  citation: 'quote',
  highlight: 'highlight',
  excerpt: 'excerpt',
  annotate: 'annotate',
  note: 'note',
  colorTerm: 'palette',
}

const currentPaletteName = computed(
  () => readerPalettes.find((palette) => palette.id === props.modelValue.paletteId)?.name ?? '宣纸',
)

const fontPreviewStyle = computed(() => ({
  fontFamily: readerFontStack(props.modelValue.fontFamily),
  fontWeight: String(props.modelValue.fontWeight),
  fontSize: `${Math.min(props.modelValue.fontSize, 20)}px`,
  lineHeight: String(Math.min(props.modelValue.lineHeight, 1.9)),
  letterSpacing: `${props.modelValue.letterSpacing}px`,
  wordSpacing: `${props.modelValue.wordSpacing}px`,
}))

watch(tab, () => {
  void nextTick(() => {
    if (scrollRef.value) scrollRef.value.scrollTop = 0
  })
})

function paletteColors(id: string) {
  return resolveReaderPalette(id, props.themeSide)
}

function update<K extends keyof ReaderPreferences>(key: K, value: ReaderPreferences[K]) {
  emit('update:modelValue', { ...props.modelValue, [key]: value })
}

function paletteStyle(id: string) {
  const colors = resolveReaderPalette(id, props.themeSide)

  return {
    backgroundColor: colors.background,
    color: colors.text,
    borderColor: id === props.modelValue.paletteId ? colors.accent : colors.border,
  }
}

function selectPalette(id: string) {
  emit('update:modelValue', {
    ...props.modelValue,
    paletteId: id,
    customBackgroundEnabled: false,
    customTextEnabled: false,
  })
}

function toggleCustomBackground() {
  update('customBackgroundEnabled', !props.modelValue.customBackgroundEnabled)
}

function updateCustomBackgroundColor(event: Event) {
  const value = (event.target as HTMLInputElement).value
  update('customBackgroundColor', value)
}

function toggleCustomText() {
  update('customTextEnabled', !props.modelValue.customTextEnabled)
}

function updateCustomTextColor(event: Event) {
  const value = (event.target as HTMLInputElement).value
  update('customTextColor', value)
}

const basePalette = computed(() => resolveReaderPalette(props.modelValue.paletteId, props.themeSide))
const chromeDefaultColor = computed(() => basePalette.value.background)
const sidebarDefaultColorValue = computed(() => {
  const palette = basePalette.value

  return defaultSidebarColor({
    canvas: palette.background,
    surface: palette.surface,
    surfaceMuted: palette.surfaceMuted,
    text: palette.text,
    accent: palette.accent,
    border: palette.border,
    onAccent: palette.onAccent,
  })
})

function updateChromeColor(event: Event) {
  update('chromeColor', (event.target as HTMLInputElement).value)
}

function updateSidebarColor(event: Event) {
  update('sidebarColor', (event.target as HTMLInputElement).value)
}

function toggleSelectionAction(action: ReaderSelectionAction) {
  const current = props.modelValue.selectionActions
  const next = current.includes(action)
    ? current.filter((item) => item !== action)
    : [...current, action]
  emit('update:modelValue', { ...props.modelValue, selectionActions: next })
}

function toggleBehavior(
  key: 'hideScrollbar' | 'autoHideCursor' | 'reverseWheel' | 'autoNextChapter' | 'copyWithCitation',
) {
  emit('update:modelValue', { ...props.modelValue, [key]: !props.modelValue[key] })
}

function segmentClass(active: boolean): string {
  return active
    ? 'bg-accent text-on-accent shadow-sm'
    : 'text-ink/55 hover:bg-surface-muted hover:text-ink'
}
</script>

<template>
  <aside
    class="chrome-scope absolute inset-y-0 right-0 z-20 flex flex-col border-l border-line bg-canvas shadow-xl"
    :class="{ 'select-none': resizing }"
    :style="{ width: `${settingsWidth}px`, maxWidth: '100vw' }"
    aria-label="阅读设置"
  >
    <header class="flex shrink-0 items-center justify-between gap-3 border-b border-line px-4 py-3">
      <div class="flex min-w-0 items-center gap-2.5">
        <span
          class="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-surface-muted text-ink/55"
        >
          <ReaderIcon name="settings" class="h-4 w-4" />
        </span>
        <div class="min-w-0">
          <p class="text-[10px] tracking-[0.18em] text-ink/35">READING</p>
          <h2 class="truncate text-sm font-medium leading-5">阅读设置</h2>
        </div>
      </div>
      <button
        type="button"
        class="rounded-md p-1.5 text-ink/40 transition hover:bg-surface-muted hover:text-ink"
        aria-label="关闭阅读设置"
        @click="emit('close')"
      >
        <ReaderIcon name="close" />
      </button>
    </header>

    <nav
      class="grid shrink-0 grid-cols-5 gap-1 border-b border-line px-2 py-2"
      role="tablist"
      aria-label="阅读设置分类"
    >
      <button
        v-for="item in TABS"
        :key="item.value"
        type="button"
        role="tab"
        :aria-selected="tab === item.value"
        :title="item.label"
        class="flex flex-col items-center gap-1 rounded-lg px-1 py-2 text-[10px] transition"
        :class="
          tab === item.value
            ? 'bg-surface-muted text-ink'
            : 'text-ink/40 hover:bg-surface-muted/60 hover:text-ink/70'
        "
        @click="tab = item.value"
      >
        <ReaderIcon :name="item.icon" class="h-4 w-4" />
        <span class="leading-none">{{ item.label }}</span>
      </button>
    </nav>

    <div ref="scrollRef" class="min-h-0 flex-1 space-y-3 overflow-y-auto px-3 py-3">
      <!-- 排版 -->
      <template v-if="tab === 'typography'">
        <ReaderSettingsSection label="正文排版" icon="layout">
          <div class="space-y-1">
            <ReaderSettingRange
              label="字号"
              :model-value="modelValue.fontSize"
              :min="readerPreferenceLimits.fontSize.min"
              :max="readerPreferenceLimits.fontSize.max"
              :step="readerPreferenceLimits.fontSize.step"
              :value-text="`${modelValue.fontSize} px`"
              @update:model-value="update('fontSize', $event)"
            />
            <ReaderSettingRange
              label="行距"
              :model-value="modelValue.lineHeight"
              :min="readerPreferenceLimits.lineHeight.min"
              :max="readerPreferenceLimits.lineHeight.max"
              :step="readerPreferenceLimits.lineHeight.step"
              :value-text="modelValue.lineHeight.toFixed(1)"
              @update:model-value="update('lineHeight', $event)"
            />
            <ReaderSettingRange
              label="字间距"
              :model-value="modelValue.letterSpacing"
              :min="readerPreferenceLimits.letterSpacing.min"
              :max="readerPreferenceLimits.letterSpacing.max"
              :step="readerPreferenceLimits.letterSpacing.step"
              :value-text="`${modelValue.letterSpacing.toFixed(1)} px`"
              @update:model-value="update('letterSpacing', $event)"
            />
            <ReaderSettingRange
              label="词间距"
              :model-value="modelValue.wordSpacing"
              :min="readerPreferenceLimits.wordSpacing.min"
              :max="readerPreferenceLimits.wordSpacing.max"
              :step="readerPreferenceLimits.wordSpacing.step"
              :value-text="`${modelValue.wordSpacing.toFixed(1)} px`"
              @update:model-value="update('wordSpacing', $event)"
            />
            <ReaderSettingRange
              label="段间距"
              :model-value="modelValue.paragraphSpacing"
              :min="readerPreferenceLimits.paragraphSpacing.min"
              :max="readerPreferenceLimits.paragraphSpacing.max"
              :step="readerPreferenceLimits.paragraphSpacing.step"
              :value-text="`${modelValue.paragraphSpacing.toFixed(1)} em`"
              @update:model-value="update('paragraphSpacing', $event)"
            />
            <ReaderSettingRange
              label="首行缩进"
              :model-value="modelValue.firstLineIndent"
              :min="readerPreferenceLimits.firstLineIndent.min"
              :max="readerPreferenceLimits.firstLineIndent.max"
              :step="readerPreferenceLimits.firstLineIndent.step"
              :value-text="`${modelValue.firstLineIndent.toFixed(1)} 字`"
              @update:model-value="update('firstLineIndent', $event)"
            />
          </div>
        </ReaderSettingsSection>

        <ReaderSettingsSection label="页面与留白" icon="sidebar">
          <div class="space-y-1">
            <ReaderSettingRange
              label="页宽"
              :model-value="modelValue.pageWidth"
              :min="readerPreferenceLimits.pageWidth.min"
              :max="readerPreferenceLimits.pageWidth.max"
              :step="readerPreferenceLimits.pageWidth.step"
              :value-text="`${modelValue.pageWidth} px`"
              @update:model-value="update('pageWidth', $event)"
            />
            <ReaderSettingRange
              label="左右边距"
              :model-value="modelValue.horizontalInset"
              :min="readerPreferenceLimits.horizontalInset.min"
              :max="readerPreferenceLimits.horizontalInset.max"
              :step="readerPreferenceLimits.horizontalInset.step"
              :value-text="`${modelValue.horizontalInset} px`"
              @update:model-value="update('horizontalInset', $event)"
            />
            <ReaderSettingRange
              label="上下边距"
              :model-value="modelValue.verticalInset"
              :min="readerPreferenceLimits.verticalInset.min"
              :max="readerPreferenceLimits.verticalInset.max"
              :step="readerPreferenceLimits.verticalInset.step"
              :value-text="`${modelValue.verticalInset} px`"
              hint="在顶栏、底栏与正文之间增加留白。"
              @update:model-value="update('verticalInset', $event)"
            />
          </div>
        </ReaderSettingsSection>

        <ReaderSettingsSection label="分段与标题" icon="list">
          <div class="space-y-1">
            <ReaderSettingSwitch
              label="中文换行优化"
              description="避免中文标点出现在行首或行尾。"
              :model-value="modelValue.cjkWrapOptimize"
              @update:model-value="update('cjkWrapOptimize', $event)"
            />
            <ReaderSettingSwitch
              label="粘性章节标题"
              description="正文滚动时保持当前章节标题可见。"
              :model-value="modelValue.stickyChapterTitle"
              @update:model-value="update('stickyChapterTitle', $event)"
            />
            <div
              v-if="canEditChapterRules"
              class="flex items-center justify-between gap-3 rounded-lg px-2 py-2"
            >
              <div class="min-w-0">
                <p class="text-xs text-ink/70">TXT 分章</p>
                <p class="mt-0.5 text-[11px] leading-5 text-ink/35">调整 TXT 章节识别规则。</p>
              </div>
              <Button variant="secondary" size="xs" @click="emit('open-chapter-rules')">
                <ReaderIcon name="list" class="h-3.5 w-3.5" />
                章节规则
              </Button>
            </div>
          </div>
        </ReaderSettingsSection>
      </template>

      <!-- 字体 -->
      <template v-else-if="tab === 'font'">
        <ReaderSettingsSection label="预览" icon="font">
          <div class="rounded-lg bg-surface-muted/60 px-3 py-3">
            <p class="text-[10px] tracking-[0.18em] text-ink/35">PREVIEW</p>
            <p class="mt-2 text-ink" :style="fontPreviewStyle">观澜 · 阅读示例</p>
            <p class="mt-1 text-ink/60" :style="fontPreviewStyle">
              文字是安静的河，阅读让它在心里起澜。
            </p>
          </div>
        </ReaderSettingsSection>

        <ReaderSettingsSection label="字体" icon="font">
          <div class="space-y-1.5">
            <button
              v-for="option in fontOptions"
              :key="option.value"
              type="button"
              class="flex w-full items-center justify-between rounded-lg border px-3 py-2 text-left text-sm transition"
              :class="
                modelValue.fontFamily === option.value
                  ? 'border-accent/60 bg-surface-muted text-ink'
                  : 'border-line/70 text-ink/65 hover:bg-surface-muted/60'
              "
              :aria-pressed="modelValue.fontFamily === option.value"
              @click="update('fontFamily', option.value)"
            >
              <span :style="{ fontFamily: readerFontStack(option.value) }">{{ option.label }}</span>
              <ReaderIcon
                v-if="modelValue.fontFamily === option.value"
                name="check"
                class="h-3.5 w-3.5 text-accent"
              />
            </button>
          </div>

          <div class="mt-3">
            <p class="mb-1.5 text-[11px] text-ink/45">字重</p>
            <div class="flex rounded-lg border border-line/70 bg-surface/60 p-1">
              <button
                v-for="option in fontWeightOptions"
                :key="option.value"
                type="button"
                class="flex-1 rounded-md px-2 py-1.5 text-xs transition"
                :class="segmentClass(modelValue.fontWeight === option.value)"
                :aria-pressed="modelValue.fontWeight === option.value"
                @click="update('fontWeight', option.value)"
              >
                {{ option.label }}
              </button>
            </div>
          </div>

          <ReaderSettingSwitch
            class="mt-2"
            label="覆盖书籍字体"
            description="关闭后 EPUB 使用出版方字体。"
            :model-value="modelValue.overrideBookFont"
            @update:model-value="update('overrideBookFont', $event)"
          />
        </ReaderSettingsSection>

        <ReaderSettingsSection label="对齐" icon="align-left">
          <div class="flex rounded-lg border border-line/70 bg-surface/60 p-1">
            <button
              v-for="option in alignOptions"
              :key="option.value"
              type="button"
              class="flex flex-1 items-center justify-center gap-1.5 rounded-md px-2 py-1.5 text-xs transition"
              :class="segmentClass(modelValue.textAlign === option.value)"
              :aria-pressed="modelValue.textAlign === option.value"
              @click="update('textAlign', option.value)"
            >
              <ReaderIcon :name="option.icon" class="h-3.5 w-3.5" />
              {{ option.label }}
            </button>
          </div>
        </ReaderSettingsSection>
      </template>

      <!-- 阅读 -->
      <template v-else-if="tab === 'reading'">
        <ReaderSettingsSection
          v-if="mode === 'epub' && modelValue.readerFlow === 'paginated'"
          label="翻页布局"
          icon="book"
        >
          <ReaderSettingSwitch
            label="双页翻页"
            description="宽窗口下左右并排两页；窗口较窄时自动退回单页。"
            :model-value="modelValue.readerSpread === 'double'"
            @update:model-value="update('readerSpread', $event ? 'double' : 'single')"
          />
        </ReaderSettingsSection>

        <ReaderSettingsSection label="阅读尺" icon="ruler">
          <ReaderSettingSwitch
            label="启用阅读尺"
            description="聚焦当前行，淡化其他行。"
            :model-value="modelValue.readingRuler"
            @update:model-value="update('readingRuler', $event)"
          />
          <div v-if="modelValue.readingRuler" class="mt-1 space-y-1 border-t border-line/60 pt-2">
            <ReaderSettingRange
              label="聚焦行数"
              :model-value="modelValue.rulerFocusLines"
              :min="readerPreferenceLimits.rulerFocusLines.min"
              :max="readerPreferenceLimits.rulerFocusLines.max"
              :step="readerPreferenceLimits.rulerFocusLines.step"
              :value-text="String(modelValue.rulerFocusLines)"
              @update:model-value="update('rulerFocusLines', $event)"
            />
            <ReaderSettingRange
              label="非聚焦行透明度"
              :model-value="modelValue.rulerDimOpacity"
              :min="readerPreferenceLimits.rulerDimOpacity.min"
              :max="readerPreferenceLimits.rulerDimOpacity.max"
              :step="readerPreferenceLimits.rulerDimOpacity.step"
              :value-text="`${Math.round(modelValue.rulerDimOpacity * 100)}%`"
              hint="数值越低，其他行越淡。"
              @update:model-value="update('rulerDimOpacity', $event)"
            />
            <ReaderSettingSwitch
              label="淡化章节标题"
              :model-value="modelValue.rulerDimStickyTitle"
              @update:model-value="update('rulerDimStickyTitle', $event)"
            />
            <ReaderSettingSwitch
              label="切换过渡"
              :model-value="modelValue.rulerTransitionEnabled"
              @update:model-value="update('rulerTransitionEnabled', $event)"
            />
            <p class="px-2 pt-1 text-[11px] leading-5 text-ink/35">
              开启后滚轮与翻页键按内容行移动聚焦带，正文自动跟随；文本选择不受影响。
            </p>
          </div>
        </ReaderSettingsSection>

        <ReaderSettingsSection label="阅读行为" icon="eye">
          <div class="space-y-1">
            <ReaderSettingSwitch
              v-for="toggle in behaviorToggles"
              :key="toggle.key"
              :label="toggle.label"
              :model-value="modelValue[toggle.key]"
              @update:model-value="toggleBehavior(toggle.key)"
            />
          </div>
        </ReaderSettingsSection>

        <ReaderSettingsSection label="顶栏与底栏" icon="pin">
          <ReaderSettingSwitch
            label="固定显示"
            description="关闭后移入窗口顶部或底部边缘再出现。"
            :model-value="modelValue.chromePinned"
            @update:model-value="update('chromePinned', $event)"
          />
        </ReaderSettingsSection>

        <ReaderSettingsSection
          label="选区工具栏"
          icon="highlight"
          description="选中文字后浮条上显示的操作。"
        >
          <div class="flex flex-wrap gap-1.5">
            <button
              v-for="action in readerSelectionActions"
              :key="action.id"
              type="button"
              class="inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-[11px] transition"
              :class="
                modelValue.selectionActions.includes(action.id)
                  ? 'border-accent/50 bg-accent/10 text-accent'
                  : 'border-line/70 text-ink/45 hover:border-accent/30 hover:bg-surface-muted hover:text-ink/70'
              "
              :aria-pressed="modelValue.selectionActions.includes(action.id)"
              @click="toggleSelectionAction(action.id)"
            >
              <ReaderIcon :name="selectionActionIcons[action.id]" class="h-3 w-3" />
              {{ action.label }}
            </button>
          </div>
        </ReaderSettingsSection>
      </template>

      <!-- 配色 -->
      <template v-else-if="tab === 'color'">
        <ReaderSettingsSection
          label="外观分类"
          icon="settings"
          description="主题色、浮层、侧边栏与背景图统一取同一套来源。"
        >
          <div class="flex rounded-lg border border-line/70 bg-surface/60 p-1">
            <button
              v-for="option in appearanceModeOptions"
              :key="option.value"
              type="button"
              class="flex flex-1 items-center justify-center gap-1 rounded-md px-1 py-1.5 text-[11px] transition"
              :class="segmentClass(modelValue.appearanceMode === option.value)"
              :aria-pressed="modelValue.appearanceMode === option.value"
              @click="update('appearanceMode', option.value)"
            >
              <ReaderIcon :name="option.icon" class="h-3.5 w-3.5" />
              {{ option.label }}
            </button>
          </div>
          <p class="mt-2 px-1 text-[11px] leading-5 text-ink/35">
            {{
              modelValue.appearanceMode === 'follow'
                ? '四项都取设置 · 外观：主题色、浮层、侧边栏与背景图随应用主题、皮肤和背景图变化，本页不再单独配色。'
                : '四项都归阅读页自己：主题色、浮层、侧边栏与背景图互不影响应用外观，可逐项自定义颜色与透明度。'
            }}
          </p>
        </ReaderSettingsSection>

        <template v-if="modelValue.appearanceMode === 'independent'">
          <ReaderSettingsSection label="明暗侧" icon="sun">
            <div class="flex rounded-lg border border-line/70 bg-surface/60 p-1">
              <button
                v-for="option in appearanceSideOptions"
                :key="option.value"
                type="button"
                class="flex flex-1 items-center justify-center gap-1 rounded-md px-1 py-1.5 text-[11px] transition"
                :class="segmentClass(modelValue.appearanceSide === option.value)"
                :aria-pressed="modelValue.appearanceSide === option.value"
                @click="update('appearanceSide', option.value)"
              >
                <ReaderIcon :name="option.icon" class="h-3.5 w-3.5" />
                {{ option.label }}
              </button>
            </div>
          </ReaderSettingsSection>

          <ReaderSettingsSection label="阅读配色" icon="palette">
            <div class="grid grid-cols-2 gap-2">
              <button
                v-for="palette in readerPalettes"
                :key="palette.id"
                type="button"
                class="rounded-lg border p-2.5 text-left transition hover:opacity-95"
                :style="paletteStyle(palette.id)"
                :class="palette.id === modelValue.paletteId ? 'ring-2 ring-accent' : ''"
                :aria-pressed="palette.id === modelValue.paletteId"
                @click="selectPalette(palette.id)"
              >
                <span class="flex items-center justify-between gap-1 text-xs font-medium">
                  {{ palette.name }}
                  <ReaderIcon
                    v-if="palette.id === modelValue.paletteId"
                    name="check"
                    class="h-3.5 w-3.5"
                  />
                </span>
                <span class="mt-2 flex items-center gap-1">
                  <span
                    class="h-1.5 flex-1 rounded-full"
                    :style="{ backgroundColor: paletteColors(palette.id).text }"
                  ></span>
                  <span
                    class="h-1.5 flex-1 rounded-full"
                    :style="{ backgroundColor: paletteColors(palette.id).accent }"
                  ></span>
                  <span
                    class="h-1.5 flex-1 rounded-full"
                    :style="{ backgroundColor: paletteColors(palette.id).border }"
                  ></span>
                </span>
              </button>
            </div>
            <p class="mt-2 px-1 text-[11px] leading-5 text-ink/35">
              当前：{{ currentPaletteName }}
            </p>
          </ReaderSettingsSection>

          <ReaderSettingsSection label="自定义背景色" icon="image">
            <ReaderSettingSwitch
              label="启用自定义背景"
              description="只覆盖阅读页背景，正文颜色会自动适配；支持透明度。"
              :model-value="modelValue.customBackgroundEnabled"
              @update:model-value="toggleCustomBackground"
            />
            <div
              v-if="modelValue.customBackgroundEnabled"
              class="mt-2 flex items-center gap-2 rounded-lg border border-line/70 bg-surface/60 p-2"
            >
              <input
                :value="modelValue.customBackgroundColor"
                type="color"
                aria-label="自定义阅读背景色"
                class="h-8 w-10 cursor-pointer rounded border border-line bg-transparent p-0.5"
                @input="updateCustomBackgroundColor"
              />
              <span class="rounded bg-surface-muted px-1.5 py-0.5 font-mono text-[11px] text-ink/55">
                {{ modelValue.customBackgroundColor }}
              </span>
              <span class="ml-auto text-[10px] text-ink/35">背景已覆盖</span>
            </div>
            <ReaderSettingRange
              v-if="modelValue.customBackgroundEnabled"
              label="背景色不透明度"
              :model-value="modelValue.customBackgroundOpacity"
              :min="readerPreferenceLimits.customBackgroundOpacity.min"
              :max="readerPreferenceLimits.customBackgroundOpacity.max"
              :step="readerPreferenceLimits.customBackgroundOpacity.step"
              :value-text="`${Math.round(modelValue.customBackgroundOpacity * 100)}%`"
              aria-label="自定义阅读背景色不透明度"
              hint="降低后自定义背景色会与阅读配色融合；背景图浓度在「背景」页单独调整。"
              @update:model-value="update('customBackgroundOpacity', $event)"
            />
          </ReaderSettingsSection>

          <ReaderSettingsSection label="自定义正文色" icon="font">
            <ReaderSettingSwitch
              label="启用自定义正文色"
              description="只覆盖阅读页正文，标题与次要文字会按它自动推导。"
              :model-value="modelValue.customTextEnabled"
              @update:model-value="toggleCustomText"
            />
            <div
              v-if="modelValue.customTextEnabled"
              class="mt-2 flex items-center gap-2 rounded-lg border border-line/70 bg-surface/60 p-2"
            >
              <input
                :value="modelValue.customTextColor"
                type="color"
                aria-label="自定义阅读正文色"
                class="h-8 w-10 cursor-pointer rounded border border-line bg-transparent p-0.5"
                @input="updateCustomTextColor"
              />
              <span class="rounded bg-surface-muted px-1.5 py-0.5 font-mono text-[11px] text-ink/55">
                {{ modelValue.customTextColor }}
              </span>
            </div>
          </ReaderSettingsSection>

          <ReaderSettingsSection
            label="浮层"
            icon="settings"
            description="顶栏、底栏与设置面板的颜色来源；不透明度调低后背景图会透出。"
          >
            <div class="flex items-center gap-2 rounded-lg border border-line/70 bg-surface/60 p-2">
              <input
                :value="modelValue.chromeColor ?? chromeDefaultColor"
                type="color"
                aria-label="浮层颜色"
                class="h-8 w-10 cursor-pointer rounded border border-line bg-transparent p-0.5"
                @input="updateChromeColor"
              />
              <span class="rounded bg-surface-muted px-1.5 py-0.5 font-mono text-[11px] text-ink/55">
                {{ modelValue.chromeColor ?? '跟随本页' }}
              </span>
              <button
                v-if="modelValue.chromeColor"
                type="button"
                class="ml-auto rounded-md px-2 py-1 text-[11px] text-ink/45 transition hover:bg-surface-muted hover:text-ink"
                @click="update('chromeColor', null)"
              >
                恢复派生色
              </button>
            </div>
            <ReaderSettingRange
              label="浮层不透明度"
              :model-value="modelValue.chromeOpacity"
              :min="readerPreferenceLimits.chromeOpacity.min"
              :max="readerPreferenceLimits.chromeOpacity.max"
              :step="readerPreferenceLimits.chromeOpacity.step"
              :value-text="`${Math.round(modelValue.chromeOpacity * 100)}%`"
              aria-label="浮层不透明度"
              hint="0% 为无颜色，只剩文字与边框，背景图完全透出。"
              @update:model-value="update('chromeOpacity', $event)"
            />
          </ReaderSettingsSection>

          <ReaderSettingsSection
            label="侧边栏"
            icon="layout"
            description="目录侧栏的颜色来源；与浮层分开控制。"
          >
            <div class="flex items-center gap-2 rounded-lg border border-line/70 bg-surface/60 p-2">
              <input
                :value="modelValue.sidebarColor ?? sidebarDefaultColorValue"
                type="color"
                aria-label="侧边栏颜色"
                class="h-8 w-10 cursor-pointer rounded border border-line bg-transparent p-0.5"
                @input="updateSidebarColor"
              />
              <span class="rounded bg-surface-muted px-1.5 py-0.5 font-mono text-[11px] text-ink/55">
                {{ modelValue.sidebarColor ?? '跟随本页' }}
              </span>
              <button
                v-if="modelValue.sidebarColor"
                type="button"
                class="ml-auto rounded-md px-2 py-1 text-[11px] text-ink/45 transition hover:bg-surface-muted hover:text-ink"
                @click="update('sidebarColor', null)"
              >
                恢复派生色
              </button>
            </div>
            <ReaderSettingRange
              label="侧边栏不透明度"
              :model-value="modelValue.sidebarOpacity"
              :min="readerPreferenceLimits.sidebarOpacity.min"
              :max="readerPreferenceLimits.sidebarOpacity.max"
              :step="readerPreferenceLimits.sidebarOpacity.step"
              :value-text="`${Math.round(modelValue.sidebarOpacity * 100)}%`"
              aria-label="侧边栏不透明度"
              hint="0% 为无颜色，目录侧栏只剩文字与分隔线。"
              @update:model-value="update('sidebarOpacity', $event)"
            />
          </ReaderSettingsSection>
        </template>
      </template>

      <!-- 背景 -->
      <template v-else>
        <ReaderSettingsSection
          v-if="modelValue.appearanceMode === 'follow'"
          label="跟随设置 · 外观"
          icon="image"
        >
          <p class="text-[11px] leading-5 text-ink/50">
            背景图取设置 · 外观。想使用阅读器自己的背景图，请在「配色」页把外观分类切到「独立」。
          </p>
        </ReaderSettingsSection>

        <ReaderSettingsSection
          v-else
          label="背景图"
          icon="image"
          description="PNG / JPG / WebP，最大 10 MB；复制到资料库并随备份恢复。"
        >
          <ReaderBackgroundPanel />
        </ReaderSettingsSection>
      </template>
    </div>

    <footer class="shrink-0 border-t border-line px-3 py-2.5">
      <Button variant="ghost" size="sm" class="w-full" @click="emit('reset')">
        <ReaderIcon name="reset" class="h-3.5 w-3.5" />
        恢复默认设置
      </Button>
    </footer>

    <SidebarResizeHandle
      side="right"
      :width="settingsWidth"
      :min="SETTINGS_MIN_WIDTH"
      :max="SETTINGS_MAX_WIDTH"
      label="调整阅读设置面板宽度"
      @start="onResizePointerDown"
      @nudge="onResizeNudge"
    />
  </aside>
</template>
