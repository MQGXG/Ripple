<script setup lang="ts">
import { computed } from 'vue'
import Button from '@/components/ui/Button.vue'
import {
  readerPreferenceLimits,
  type ReaderPaletteMode,
  type ReaderPreferences,
} from '@/features/reader/services/readerPreferences'
import {
  readerSelectionActions,
  type ReaderSelectionAction,
} from '@/features/reader/services/selectionToolbar'
import ReaderBackgroundPanel from '@/features/reader/components/ReaderBackgroundPanel.vue'
import {
  readerPalettes,
  resolveReaderPalette,
  type ReaderPaletteThemeSide,
} from '@/theme/readerPalettes'

const props = defineProps<{
  modelValue: ReaderPreferences
  themeSide: ReaderPaletteThemeSide
  fullscreen: boolean
  canEditChapterRules?: boolean
}>()

const emit = defineEmits<{
  'update:modelValue': [value: ReaderPreferences]
  close: []
  reset: []
  'open-chapter-rules': []
  'toggle-fullscreen': []
}>()

const paletteModeOptions: Array<{ value: ReaderPaletteMode; label: string }> = [
  { value: 'follow', label: '跟随外观' },
  { value: 'light', label: '浅色' },
  { value: 'dark', label: '深色' },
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

const behaviorToggles = [
  { key: 'hideScrollbar', label: '隐藏滚动条' },
  { key: 'autoHideCursor', label: '自动隐藏光标' },
  { key: 'reverseWheel', label: '反转鼠标滚轮' },
  { key: 'autoNextChapter', label: '滚动到章末续章' },
  { key: 'copyWithCitation', label: '复制时附带引用来源' },
] as const

const alignOptions = [
  { value: 'left', label: '左对齐' },
  { value: 'justify', label: '两端对齐' },
] as const

const currentPaletteName = computed(
  () => readerPalettes.find((palette) => palette.id === props.modelValue.paletteId)?.name ?? '宣纸',
)

function paletteColors(id: string) {
  return resolveReaderPalette(id, props.themeSide)
}

function update<K extends keyof ReaderPreferences>(key: K, value: ReaderPreferences[K]) {
  emit('update:modelValue', { ...props.modelValue, [key]: value })
}

function updateNumber(
  key:
    | 'fontSize'
    | 'letterSpacing'
    | 'lineHeight'
    | 'pageWidth'
    | 'horizontalInset'
    | 'verticalInset'
    | 'paragraphSpacing'
    | 'firstLineIndent'
    | 'wordSpacing'
    | 'rulerFocusLines'
    | 'rulerDimOpacity',
  event: Event,
) {
  const value = Number((event.target as HTMLInputElement).value)

  if (Number.isFinite(value)) {
    update(key, value)
  }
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
  })
}

function toggleCustomBackground() {
  update('customBackgroundEnabled', !props.modelValue.customBackgroundEnabled)
}

function updateCustomBackgroundColor(event: Event) {
  const value = (event.target as HTMLInputElement).value
  update('customBackgroundColor', value)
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
</script>

<template>
  <aside
    class="absolute inset-y-0 right-0 z-20 w-[21rem] overflow-y-auto border-l border-line bg-canvas p-4 shadow-xl"
  >
    <div class="mb-4 flex items-center justify-between">
      <div>
        <p class="text-[11px] tracking-[0.18em] text-ink/35">READING</p>
        <h2 class="mt-1 text-sm font-medium">阅读设置</h2>
      </div>
      <div class="flex items-center gap-1">
        <Button
          variant="ghost"
          size="xs"
          :aria-label="fullscreen ? '退出全屏' : '进入全屏'"
          @click="emit('toggle-fullscreen')"
        >
          {{ fullscreen ? '退出全屏' : '全屏' }}
        </Button>
        <Button variant="ghost" size="xs" aria-label="关闭阅读设置" @click="emit('close')">
          ×
        </Button>
      </div>
    </div>

    <div class="space-y-5">
      <section>
        <div class="flex items-center justify-between">
          <span class="text-xs text-ink/50">字号</span>
          <span class="text-xs tabular-nums text-ink/45">{{ modelValue.fontSize }} px</span>
        </div>
        <input
          :value="modelValue.fontSize"
          type="range"
          :min="readerPreferenceLimits.fontSize.min"
          :max="readerPreferenceLimits.fontSize.max"
          :step="readerPreferenceLimits.fontSize.step"
          class="mt-2 w-full accent-accent"
          aria-label="字号"
          @input="updateNumber('fontSize', $event)"
        />
      </section>

      <section>
        <div class="flex items-center justify-between">
          <span class="text-xs text-ink/50">字间距</span>
          <span class="text-xs tabular-nums text-ink/45">
            {{ modelValue.letterSpacing.toFixed(1) }} px
          </span>
        </div>
        <input
          :value="modelValue.letterSpacing"
          type="range"
          :min="readerPreferenceLimits.letterSpacing.min"
          :max="readerPreferenceLimits.letterSpacing.max"
          :step="readerPreferenceLimits.letterSpacing.step"
          class="mt-2 w-full accent-accent"
          aria-label="字间距"
          @input="updateNumber('letterSpacing', $event)"
        />
      </section>

      <section>
        <div class="flex items-center justify-between">
          <span class="text-xs text-ink/50">行距</span>
          <span class="text-xs tabular-nums text-ink/45">{{
            modelValue.lineHeight.toFixed(1)
          }}</span>
        </div>
        <input
          :value="modelValue.lineHeight"
          type="range"
          :min="readerPreferenceLimits.lineHeight.min"
          :max="readerPreferenceLimits.lineHeight.max"
          :step="readerPreferenceLimits.lineHeight.step"
          class="mt-2 w-full accent-accent"
          aria-label="行距"
          @input="updateNumber('lineHeight', $event)"
        />
      </section>

      <section>
        <div class="flex items-center justify-between">
          <span class="text-xs text-ink/50">页宽</span>
          <span class="text-xs tabular-nums text-ink/45">{{ modelValue.pageWidth }} px</span>
        </div>
        <input
          :value="modelValue.pageWidth"
          type="range"
          :min="readerPreferenceLimits.pageWidth.min"
          :max="readerPreferenceLimits.pageWidth.max"
          :step="readerPreferenceLimits.pageWidth.step"
          class="mt-2 w-full accent-accent"
          aria-label="页宽"
          @input="updateNumber('pageWidth', $event)"
        />
      </section>

      <section>
        <div class="flex items-center justify-between">
          <span class="text-xs text-ink/50">左右边距</span>
          <span class="text-xs tabular-nums text-ink/45">
            {{ modelValue.horizontalInset }} px
          </span>
        </div>
        <input
          :value="modelValue.horizontalInset"
          type="range"
          :min="readerPreferenceLimits.horizontalInset.min"
          :max="readerPreferenceLimits.horizontalInset.max"
          :step="readerPreferenceLimits.horizontalInset.step"
          class="mt-2 w-full accent-accent"
          aria-label="左右边距"
          @input="updateNumber('horizontalInset', $event)"
        />
      </section>

      <section>
        <div class="flex items-center justify-between">
          <span class="text-xs text-ink/50">段间距</span>
          <span class="text-xs tabular-nums text-ink/45">
            {{ modelValue.paragraphSpacing.toFixed(1) }} em
          </span>
        </div>
        <input
          :value="modelValue.paragraphSpacing"
          type="range"
          :min="readerPreferenceLimits.paragraphSpacing.min"
          :max="readerPreferenceLimits.paragraphSpacing.max"
          :step="readerPreferenceLimits.paragraphSpacing.step"
          class="mt-2 w-full accent-accent"
          aria-label="段间距"
          @input="updateNumber('paragraphSpacing', $event)"
        />
      </section>

      <section>
        <div class="flex items-center justify-between">
          <span class="text-xs text-ink/50">首行缩进</span>
          <span class="text-xs tabular-nums text-ink/45">
            {{ modelValue.firstLineIndent.toFixed(1) }} 字
          </span>
        </div>
        <input
          :value="modelValue.firstLineIndent"
          type="range"
          :min="readerPreferenceLimits.firstLineIndent.min"
          :max="readerPreferenceLimits.firstLineIndent.max"
          :step="readerPreferenceLimits.firstLineIndent.step"
          class="mt-2 w-full accent-accent"
          aria-label="首行缩进"
          @input="updateNumber('firstLineIndent', $event)"
        />
      </section>

      <section>
        <div class="flex items-center justify-between">
          <span class="text-xs text-ink/50">词间距</span>
          <span class="text-xs tabular-nums text-ink/45">
            {{ modelValue.wordSpacing.toFixed(1) }} px
          </span>
        </div>
        <input
          :value="modelValue.wordSpacing"
          type="range"
          :min="readerPreferenceLimits.wordSpacing.min"
          :max="readerPreferenceLimits.wordSpacing.max"
          :step="readerPreferenceLimits.wordSpacing.step"
          class="mt-2 w-full accent-accent"
          aria-label="词间距"
          @input="updateNumber('wordSpacing', $event)"
        />
      </section>

      <section>
        <div class="flex items-center justify-between">
          <span class="text-xs text-ink/50">上下边距</span>
          <span class="text-xs tabular-nums text-ink/45">
            {{ modelValue.verticalInset }} px
          </span>
        </div>
        <input
          :value="modelValue.verticalInset"
          type="range"
          :min="readerPreferenceLimits.verticalInset.min"
          :max="readerPreferenceLimits.verticalInset.max"
          :step="readerPreferenceLimits.verticalInset.step"
          class="mt-2 w-full accent-accent"
          aria-label="上下边距"
          @input="updateNumber('verticalInset', $event)"
        />
        <p class="mt-1 text-[11px] leading-5 text-ink/30">在顶栏、底栏与正文之间增加留白。</p>
      </section>

      <section>
        <div class="flex items-center justify-between gap-2">
          <span class="text-xs text-ink/50">中文换行优化</span>
          <Button
            variant="secondary"
            size="xs"
            @click="update('cjkWrapOptimize', !modelValue.cjkWrapOptimize)"
          >
            {{ modelValue.cjkWrapOptimize ? '已开启' : '已关闭' }}
          </Button>
        </div>
        <div class="mt-2 flex items-center justify-between gap-2">
          <span class="text-xs text-ink/50">粘性章节标题</span>
          <Button
            variant="secondary"
            size="xs"
            @click="update('stickyChapterTitle', !modelValue.stickyChapterTitle)"
          >
            {{ modelValue.stickyChapterTitle ? '已开启' : '已关闭' }}
          </Button>
        </div>
        <div v-if="canEditChapterRules" class="mt-2 flex items-center justify-between gap-2">
          <span class="text-xs text-ink/50">TXT / Markdown 分章</span>
          <Button variant="ghost" size="xs" @click="emit('open-chapter-rules')"> 章节规则 </Button>
        </div>
      </section>

      <section>
        <div class="flex items-center justify-between gap-2">
          <div>
            <p class="text-xs text-ink/50">阅读尺</p>
            <p class="mt-1 text-[11px] leading-5 text-ink/35">聚焦当前行，淡化其他行。</p>
          </div>
          <Button
            variant="secondary"
            size="xs"
            @click="update('readingRuler', !modelValue.readingRuler)"
          >
            {{ modelValue.readingRuler ? '已开启' : '已关闭' }}
          </Button>
        </div>

        <template v-if="modelValue.readingRuler">
          <div class="mt-3">
            <div class="flex items-center justify-between">
              <span class="text-xs text-ink/50">聚焦行数</span>
              <span class="text-xs tabular-nums text-ink/45">{{ modelValue.rulerFocusLines }}</span>
            </div>
            <input
              :value="modelValue.rulerFocusLines"
              type="range"
              :min="readerPreferenceLimits.rulerFocusLines.min"
              :max="readerPreferenceLimits.rulerFocusLines.max"
              :step="readerPreferenceLimits.rulerFocusLines.step"
              class="mt-2 w-full accent-accent"
              aria-label="阅读尺聚焦行数"
              @input="updateNumber('rulerFocusLines', $event)"
            />
          </div>

          <div class="mt-3">
            <div class="flex items-center justify-between">
              <span class="text-xs text-ink/50">非聚焦行透明度</span>
              <span class="text-xs tabular-nums text-ink/45">
                {{ Math.round(modelValue.rulerDimOpacity * 100) }}%
              </span>
            </div>
            <input
              :value="modelValue.rulerDimOpacity"
              type="range"
              :min="readerPreferenceLimits.rulerDimOpacity.min"
              :max="readerPreferenceLimits.rulerDimOpacity.max"
              :step="readerPreferenceLimits.rulerDimOpacity.step"
              class="mt-2 w-full accent-accent"
              aria-label="阅读尺非聚焦行透明度"
              @input="updateNumber('rulerDimOpacity', $event)"
            />
            <p class="mt-1 text-[11px] leading-5 text-ink/30">数值越低，其他行越淡。</p>
          </div>

          <div class="mt-3 flex items-center justify-between gap-2">
            <span class="text-xs text-ink/50">淡化章节标题</span>
            <Button
              variant="secondary"
              size="xs"
              @click="update('rulerDimStickyTitle', !modelValue.rulerDimStickyTitle)"
            >
              {{ modelValue.rulerDimStickyTitle ? '已开启' : '已关闭' }}
            </Button>
          </div>

          <div class="mt-2 flex items-center justify-between gap-2">
            <span class="text-xs text-ink/50">切换过渡</span>
            <Button
              variant="secondary"
              size="xs"
              @click="update('rulerTransitionEnabled', !modelValue.rulerTransitionEnabled)"
            >
              {{ modelValue.rulerTransitionEnabled ? '已开启' : '已关闭' }}
            </Button>
          </div>

          <div class="mt-3 flex items-center justify-between gap-2">
            <span class="text-xs text-ink/50">操作模式</span>
            <div class="inline-flex rounded-md border border-line p-1">
              <button
                type="button"
                class="rounded px-2.5 py-1 text-xs transition"
                :class="
                  modelValue.rulerClickMode
                    ? 'bg-accent text-on-accent'
                    : 'text-ink/60 hover:bg-surface-muted'
                "
                @click="update('rulerClickMode', true)"
              >
                点击
              </button>
              <button
                type="button"
                class="rounded px-2.5 py-1 text-xs transition"
                :class="
                  !modelValue.rulerClickMode
                    ? 'bg-accent text-on-accent'
                    : 'text-ink/60 hover:bg-surface-muted'
                "
                @click="update('rulerClickMode', false)"
              >
                可选
              </button>
            </div>
          </div>
          <p class="mt-2 text-[11px] leading-5 text-ink/35">
            {{
              modelValue.rulerClickMode
                ? '左键下移、右键上移、拖动调整；按住 Alt 临时切换为可选模式。'
                : '可直接选中并标记文本；按住 Alt 临时切换为点击模式。'
            }}
          </p>
        </template>
      </section>

      <section>
        <p class="text-xs text-ink/50">选区工具栏</p>
        <p class="mt-1 text-[11px] leading-5 text-ink/30">选中文字后浮条上显示的操作。</p>
        <div class="mt-2 flex flex-wrap gap-1.5">
          <button
            v-for="action in readerSelectionActions"
            :key="action.id"
            type="button"
            class="rounded-md border px-2.5 py-1 text-xs transition"
            :class="
              modelValue.selectionActions.includes(action.id)
                ? 'border-accent bg-accent/10 text-accent'
                : 'border-line text-ink/45 hover:bg-surface-muted'
            "
            :aria-pressed="modelValue.selectionActions.includes(action.id)"
            @click="toggleSelectionAction(action.id)"
          >
            {{ action.label }}
          </button>
        </div>
      </section>

      <section>
        <p class="text-xs text-ink/50">字体</p>
        <div class="mt-2 inline-flex flex-wrap rounded-md border border-line p-1">
          <button
            v-for="option in fontOptions"
            :key="option.value"
            type="button"
            class="rounded px-3 py-1.5 text-xs transition"
            :class="
              modelValue.fontFamily === option.value
                ? 'bg-accent text-on-accent'
                : 'text-ink/60 hover:bg-surface-muted'
            "
            @click="update('fontFamily', option.value)"
          >
            {{ option.label }}
          </button>
        </div>

        <div class="mt-3 flex items-center justify-between gap-2">
          <span class="text-xs text-ink/50">字重</span>
          <div class="inline-flex rounded-md border border-line p-1">
            <button
              v-for="option in fontWeightOptions"
              :key="option.value"
              type="button"
              class="rounded px-2.5 py-1 text-xs transition"
              :class="
                modelValue.fontWeight === option.value
                  ? 'bg-accent text-on-accent'
                  : 'text-ink/60 hover:bg-surface-muted'
              "
              @click="update('fontWeight', option.value)"
            >
              {{ option.label }}
            </button>
          </div>
        </div>

        <div class="mt-3 flex items-center justify-between gap-2">
          <div>
            <p class="text-xs text-ink/50">覆盖书籍字体</p>
            <p class="mt-1 text-[11px] leading-5 text-ink/30">关闭后 EPUB 使用出版方字体。</p>
          </div>
          <Button
            variant="secondary"
            size="xs"
            @click="update('overrideBookFont', !modelValue.overrideBookFont)"
          >
            {{ modelValue.overrideBookFont ? '已开启' : '已关闭' }}
          </Button>
        </div>
      </section>

      <section>
        <p class="text-xs text-ink/50">对齐</p>
        <div class="mt-2 inline-flex rounded-md border border-line p-1">
          <button
            v-for="option in alignOptions"
            :key="option.value"
            type="button"
            class="rounded px-3 py-1.5 text-xs transition"
            :class="
              modelValue.textAlign === option.value
                ? 'bg-accent text-on-accent'
                : 'text-ink/60 hover:bg-surface-muted'
            "
            @click="update('textAlign', option.value)"
          >
            {{ option.label }}
          </button>
        </div>
      </section>

      <section>
        <div class="flex items-center justify-between gap-3">
          <div>
            <p class="text-xs text-ink/50">顶栏与底栏</p>
            <p class="mt-1 text-[11px] leading-5 text-ink/35">
              固定显示，或取消固定后移到窗口边缘再出现。
            </p>
          </div>
          <Button
            variant="secondary"
            size="xs"
            @click="update('chromePinned', !modelValue.chromePinned)"
          >
            {{ modelValue.chromePinned ? '已固定' : '自动隐藏' }}
          </Button>
        </div>
      </section>

      <section>
        <p class="text-xs text-ink/50">阅读行为</p>
        <div class="mt-2 space-y-2">
          <div
            v-for="toggle in behaviorToggles"
            :key="toggle.key"
            class="flex items-center justify-between gap-2"
          >
            <span class="text-xs text-ink/50">{{ toggle.label }}</span>
            <Button variant="secondary" size="xs" @click="toggleBehavior(toggle.key)">
              {{ modelValue[toggle.key] ? '已开启' : '已关闭' }}
            </Button>
          </div>
        </div>
      </section>

      <section>
        <div class="flex items-center justify-between">
          <p class="text-xs text-ink/50">阅读配色</p>
          <span class="text-[11px] text-ink/35">{{ currentPaletteName }}</span>
        </div>
        <div class="mt-2 grid grid-cols-2 gap-2">
          <button
            v-for="palette in readerPalettes"
            :key="palette.id"
            type="button"
            class="rounded-md border p-2 text-left transition hover:opacity-90"
            :style="paletteStyle(palette.id)"
            :class="palette.id === modelValue.paletteId ? 'ring-1 ring-accent' : ''"
            :aria-pressed="palette.id === modelValue.paletteId"
            @click="selectPalette(palette.id)"
          >
            <span class="block text-xs font-medium">{{ palette.name }}</span>
            <span class="mt-1 flex gap-1">
              <span
                class="h-1.5 w-4 rounded-full"
                :style="{ backgroundColor: paletteColors(palette.id).text }"
              ></span>
              <span
                class="h-1.5 w-4 rounded-full"
                :style="{ backgroundColor: paletteColors(palette.id).accent }"
              ></span>
              <span
                class="h-1.5 w-4 rounded-full"
                :style="{ backgroundColor: paletteColors(palette.id).border }"
              ></span>
            </span>
          </button>
        </div>
      </section>

      <section>
        <div class="flex items-center justify-between gap-2">
          <div>
            <p class="text-xs text-ink/50">自定义背景色</p>
            <p class="mt-1 text-[11px] leading-5 text-ink/35">
              只覆盖阅读页背景，正文颜色会自动适配；关闭后恢复配色背景。
            </p>
          </div>
          <Button variant="secondary" size="xs" @click="toggleCustomBackground">
            {{ modelValue.customBackgroundEnabled ? '已开启' : '已关闭' }}
          </Button>
        </div>

        <div v-if="modelValue.customBackgroundEnabled" class="mt-3 flex items-center gap-3">
          <input
            :value="modelValue.customBackgroundColor"
            type="color"
            aria-label="自定义阅读背景色"
            class="h-9 w-12 cursor-pointer rounded border border-line bg-transparent p-0.5"
            @input="updateCustomBackgroundColor"
          />
          <span class="rounded border border-line bg-surface/60 px-2 py-1 font-mono text-[11px] text-ink/55">
            {{ modelValue.customBackgroundColor }}
          </span>
          <span class="text-[11px] text-ink/30">背景已覆盖当前配色</span>
        </div>
      </section>

      <ReaderBackgroundPanel />

      <section>
        <p class="text-xs text-ink/50">配色模式</p>
        <div class="mt-2 inline-flex rounded-md border border-line p-1">
          <button
            v-for="option in paletteModeOptions"
            :key="option.value"
            type="button"
            class="rounded px-2.5 py-1.5 text-xs transition"
            :class="
              modelValue.paletteMode === option.value
                ? 'bg-accent text-on-accent'
                : 'text-ink/60 hover:bg-surface-muted'
            "
            @click="update('paletteMode', option.value)"
          >
            {{ option.label }}
          </button>
        </div>
        <p class="mt-2 text-[11px] leading-5 text-ink/35">
          「跟随外观」会随应用的浅色 / 深色切换；选择浅色或深色可让阅读页保持固定配色。
        </p>
      </section>

      <div class="border-t border-line pt-3">
        <Button variant="ghost" size="sm" class="w-full" @click="emit('reset')">
          恢复阅读默认设置
        </Button>
      </div>
    </div>
  </aside>
</template>
