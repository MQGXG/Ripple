<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'

const props = defineProps<{
  open: boolean
  anchor: { left: number; top: number } | null
}>()

const emit = defineEmits<{
  pick: [rows: number, cols: number]
  close: []
}>()

const MAX_ROWS = 8
const MAX_COLS = 8
const PANEL_WIDTH = 232

const root = ref<HTMLElement | null>(null)
const hovered = ref({ rows: 0, cols: 0 })

const panelStyle = computed(() => {
  if (!props.anchor) return undefined

  const left = Math.min(
    Math.max(8, props.anchor.left),
    Math.max(8, window.innerWidth - PANEL_WIDTH - 8),
  )

  return {
    left: `${left}px`,
    top: `${Math.max(8, props.anchor.top)}px`,
  }
})

const label = computed(() =>
  hovered.value.rows > 0 && hovered.value.cols > 0
    ? `${hovered.value.cols}列 x ${hovered.value.rows}行`
    : '选择表格大小',
)

watch(
  () => props.open,
  (open) => {
    if (open) hovered.value = { rows: 0, cols: 0 }
  },
)

function pick(rows: number, cols: number) {
  hovered.value = { rows, cols }
  emit('pick', rows, cols)
  emit('close')
}

function onPointerDown(event: PointerEvent) {
  if (!props.open) return

  const target = event.target as Node | null
  if (target && root.value?.contains(target)) return
  // 表格入口自己负责开关，点它不触发“点外部关闭”。
  if (target instanceof Element && target.closest('[data-writer-table-trigger]')) return

  emit('close')
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape' && props.open) emit('close')
}

onMounted(() => {
  document.addEventListener('pointerdown', onPointerDown)
  document.addEventListener('keydown', onKeydown)
})

onBeforeUnmount(() => {
  document.removeEventListener('pointerdown', onPointerDown)
  document.removeEventListener('keydown', onKeydown)
})
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      ref="root"
      class="fixed z-[70] w-[232px] rounded-lg border border-line bg-canvas/95 p-3 shadow-xl backdrop-blur"
      :style="panelStyle"
      data-writer-table-picker
      role="dialog"
      aria-label="插入表格"
    >
      <p class="mb-2 text-center text-[11px] text-ink/55">{{ label }}</p>

      <div class="flex flex-col gap-1">
        <div v-for="row in MAX_ROWS" :key="`row-${row}`" class="flex gap-1">
          <button
            v-for="col in MAX_COLS"
            :key="`cell-${row}-${col}`"
            type="button"
            tabindex="-1"
            class="h-5 w-5 rounded-sm border transition"
            :class="
              row <= hovered.rows && col <= hovered.cols
                ? 'border-accent bg-accent/25'
                : 'border-line bg-canvas hover:border-accent/50'
            "
            :aria-label="`${row}行${col}列`"
            @mouseenter="hovered = { rows: row, cols: col }"
            @click="pick(row, col)"
          />
        </div>
      </div>
    </div>
  </Teleport>
</template>
