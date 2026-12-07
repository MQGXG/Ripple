<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'

import { hexToRgb, hsvToHex, rgbToHsv } from '@/theme/colorMath'

const props = withDefaults(
  defineProps<{
    modelValue: string
    alpha?: number
    presets?: readonly string[]
    label?: string
    selected?: boolean
  }>(),
  {
    alpha: 1,
    presets: () => [],
    label: '自定义颜色',
    selected: false,
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: string]
  'update:alpha': [value: number]
}>()

const PANEL_WIDTH = 248
const PANEL_HEIGHT = 372

const trigger = ref<HTMLElement | null>(null)
const panel = ref<HTMLElement | null>(null)
const open = ref(false)
const position = ref({ left: 0, top: 0 })
const hsv = ref(rgbToHsv(props.modelValue))
const hexInput = ref(props.modelValue)
let dragging = false

const color = computed(() => hsvToHex(hsv.value.h, hsv.value.s, hsv.value.v))
const solid = computed(() => {
  const { r, g, b } = hexToRgb(color.value)
  return `rgb(${r}, ${g}, ${b})`
})
const translucent = computed(() => {
  const { r, g, b } = hexToRgb(color.value)
  return `rgba(${r}, ${g}, ${b}, ${props.alpha})`
})
const triggerStyle = computed(() => ({
  backgroundImage: `linear-gradient(${translucent.value}, ${translucent.value}),
    repeating-conic-gradient(var(--ripple-muted) 0% 25%, var(--ripple-surface) 0% 50%)`,
  backgroundSize: 'auto, 8px 8px',
}))
const svBackground = computed(
  () =>
    `linear-gradient(to top, rgb(0, 0, 0), rgba(0, 0, 0, 0)),
     linear-gradient(to right, rgb(255, 255, 255), hsl(${hsv.value.h}, 100%, 50%))`,
)
const hueGradient =
  'linear-gradient(to right, hsl(0 100% 50%), hsl(60 100% 50%), hsl(120 100% 50%), hsl(180 100% 50%), hsl(240 100% 50%), hsl(300 100% 50%), hsl(360 100% 50%))'
const alphaGradient = computed(() => {
  const { r, g, b } = hexToRgb(color.value)
  return `linear-gradient(to right, rgba(${r}, ${g}, ${b}, 0.1), rgb(${r}, ${g}, ${b}))`
})

watch(
  () => props.modelValue,
  (value) => {
    if (dragging) return
    hsv.value = rgbToHsv(value)
    hexInput.value = value
  },
)

function toggle() {
  if (open.value) {
    close()
    return
  }
  const rect = trigger.value?.getBoundingClientRect()
  if (!rect) return

  let left = rect.right + 8
  if (left + PANEL_WIDTH > window.innerWidth - 8) {
    left = rect.left - PANEL_WIDTH - 8
  }
  if (left < 8) left = 8

  let top = rect.top
  if (top + PANEL_HEIGHT > window.innerHeight - 8) {
    top = Math.max(8, window.innerHeight - PANEL_HEIGHT - 8)
  }

  position.value = { left, top }
  open.value = true
  hexInput.value = color.value
  document.addEventListener('pointerdown', onOutsidePointer, true)
  document.addEventListener('keydown', onKeydown)
}

function close() {
  open.value = false
  dragging = false
  document.removeEventListener('pointerdown', onOutsidePointer, true)
  document.removeEventListener('keydown', onKeydown)
}

function onOutsidePointer(event: PointerEvent) {
  const target = event.target as Node | null
  if (target && (panel.value?.contains(target) || trigger.value?.contains(target))) return
  close()
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') close()
}

function emitColor() {
  const hex = hsvToHex(hsv.value.h, hsv.value.s, hsv.value.v)
  hexInput.value = hex
  emit('update:modelValue', hex)
}

function onHueInput(event: Event) {
  hsv.value = { ...hsv.value, h: Number((event.target as HTMLInputElement).value) }
  emitColor()
}

function onAlphaInput(event: Event) {
  emit('update:alpha', Number((event.target as HTMLInputElement).value) / 100)
}

function updateSaturationValue(event: PointerEvent) {
  const field = event.currentTarget as HTMLElement
  const rect = field.getBoundingClientRect()
  const x = Math.min(1, Math.max(0, (event.clientX - rect.left) / rect.width))
  const y = Math.min(1, Math.max(0, (event.clientY - rect.top) / rect.height))

  hsv.value = { ...hsv.value, s: x, v: 1 - y }
  emitColor()
}

function onSaturationPointerDown(event: PointerEvent) {
  dragging = true
  ;(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId)
  updateSaturationValue(event)
}

function onSaturationPointerMove(event: PointerEvent) {
  if (!dragging) return
  updateSaturationValue(event)
}

function onSaturationPointerUp() {
  dragging = false
}

function commitHex() {
  const value = hexInput.value.trim()
  const normalized = value.startsWith('#') ? value : `#${value}`

  if (!/^#[0-9a-fA-F]{6}$/.test(normalized)) {
    hexInput.value = color.value
    return
  }

  hsv.value = rgbToHsv(normalized)
  hexInput.value = normalized.toLowerCase()
  emit('update:modelValue', hexInput.value)
}

function pickPreset(value: string) {
  hsv.value = rgbToHsv(value)
  hexInput.value = value
  emit('update:modelValue', value)
}

onBeforeUnmount(close)
</script>

<template>
  <div class="inline-flex">
    <button
      ref="trigger"
      type="button"
      class="h-5 w-5 rounded-full border border-line ring-offset-2 ring-offset-sidebar transition hover:scale-110"
      :class="selected ? 'ring-2 ring-accent' : ''"
      :style="triggerStyle"
      :title="label"
      :aria-label="label"
      :aria-expanded="open"
      @click="toggle"
    />

    <Teleport to="body">
      <div
        v-if="open"
        ref="panel"
        class="fixed z-50 w-[248px] rounded-lg border border-line bg-surface p-3 text-ink shadow-lg"
        :style="{ left: `${position.left}px`, top: `${position.top}px` }"
        role="dialog"
        :aria-label="label"
      >
        <div class="mb-3 flex items-center justify-between">
          <span class="text-xs font-medium text-ink/60">自定义颜色</span>
          <button
            type="button"
            class="rounded px-1 text-base leading-none text-ink/40 transition hover:bg-surface-muted hover:text-ink"
            title="关闭"
            @click="close"
          >
            ×
          </button>
        </div>

        <div
          class="relative mb-3 h-32 w-full cursor-crosshair overflow-hidden rounded"
          :style="{ backgroundImage: svBackground }"
          @pointerdown="onSaturationPointerDown"
          @pointermove="onSaturationPointerMove"
          @pointerup="onSaturationPointerUp"
          @pointercancel="onSaturationPointerUp"
        >
          <span
            class="pointer-events-none absolute h-3 w-3 -translate-x-1/2 -translate-y-1/2 rounded-full border border-surface shadow"
            :style="{
              left: `${hsv.s * 100}%`,
              top: `${(1 - hsv.v) * 100}%`,
              backgroundColor: solid,
            }"
          />
        </div>

        <label class="mb-1 block text-[11px] text-ink/45" for="writer-hue">色相</label>
        <input
          id="writer-hue"
          class="mb-3 h-2 w-full cursor-pointer appearance-none rounded-full accent-accent"
          :style="{ backgroundImage: hueGradient }"
          type="range"
          min="0"
          max="360"
          :value="hsv.h"
          @input="onHueInput"
        />

        <label class="mb-1 block text-[11px] text-ink/45" for="writer-alpha">
          不透明度 {{ Math.round(alpha * 100) }}%
        </label>
        <input
          id="writer-alpha"
          class="mb-3 h-2 w-full cursor-pointer appearance-none rounded-full accent-accent"
          :style="{ backgroundImage: alphaGradient }"
          type="range"
          min="10"
          max="100"
          :value="Math.round(alpha * 100)"
          @input="onAlphaInput"
        />

        <div class="mb-3 flex items-center gap-2">
          <span class="h-6 w-6 shrink-0 rounded border border-line" :style="{ backgroundColor: solid }" />
          <input
            v-model="hexInput"
            class="h-7 min-w-0 flex-1 rounded border border-line bg-canvas px-2 font-mono text-xs text-ink outline-none focus:border-accent"
            maxlength="7"
            spellcheck="false"
            aria-label="十六进制颜色"
            @change="commitHex"
            @blur="commitHex"
          />
        </div>

        <div class="grid grid-cols-8 gap-1.5">
          <button
            v-for="preset in presets"
            :key="preset"
            type="button"
            class="h-5 w-5 rounded-full border border-line transition hover:scale-110"
            :class="preset.toLowerCase() === color ? 'ring-2 ring-accent ring-offset-1 ring-offset-surface' : ''"
            :style="{ backgroundColor: preset }"
            :title="preset"
            :aria-label="preset"
            @click="pickPreset(preset)"
          />
        </div>
      </div>
    </Teleport>
  </div>
</template>
