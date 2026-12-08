<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref, watch } from 'vue'

import type { ContextMenuItem } from './useContextMenu'

const props = withDefaults(
  defineProps<{
    open: boolean
    x: number
    y: number
    items: ContextMenuItem[]
    width?: number
  }>(),
  { width: 144 },
)

const emit = defineEmits<{
  select: [id: string]
  close: []
}>()

const menuRef = ref<HTMLElement | null>(null)
const position = ref({ left: 0, top: 0 })
let listening = false

watch(
  () => props.open,
  async (open) => {
    if (!open) {
      removeListeners()
      return
    }

    position.value = { left: props.x, top: props.y }
    addListeners()
    await nextTick()
    clampPosition()
    focusFirstItem()
  },
)

onBeforeUnmount(removeListeners)

function clampPosition(): void {
  const rect = menuRef.value?.getBoundingClientRect()
  const width = rect?.width || props.width
  const height = rect?.height || props.items.length * 32 + 8
  const margin = 8

  position.value = {
    left: Math.max(margin, Math.min(props.x, window.innerWidth - width - margin)),
    top: Math.max(margin, Math.min(props.y, window.innerHeight - height - margin)),
  }
}

function focusableItems(): HTMLElement[] {
  return Array.from(
    menuRef.value?.querySelectorAll<HTMLElement>('[role="menuitem"]:not([aria-disabled="true"])') ??
      [],
  )
}

function focusFirstItem(): void {
  const first = focusableItems()[0]
  if (first) {
    first.focus()
  } else {
    menuRef.value?.focus()
  }
}

function onKeydown(event: KeyboardEvent): void {
  if (event.key === 'Escape' || event.key === 'Tab') {
    event.preventDefault()
    emit('close')
    return
  }

  if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return

  event.preventDefault()
  const items = focusableItems()
  if (items.length === 0) return

  const current = items.indexOf(document.activeElement as HTMLElement)

  if (event.key === 'Home') {
    items[0]?.focus()
    return
  }

  if (event.key === 'End') {
    items[items.length - 1]?.focus()
    return
  }

  const delta = event.key === 'ArrowDown' ? 1 : -1
  const next = current < 0 ? 0 : (current + delta + items.length) % items.length
  items[next]?.focus()
}

function selectItem(item: ContextMenuItem): void {
  if (item.disabled) return
  emit('select', item.id)
  emit('close')
}

function close(): void {
  emit('close')
}

function addListeners(): void {
  if (listening) return
  listening = true
  window.addEventListener('resize', close)
  window.addEventListener('scroll', close, true)
}

function removeListeners(): void {
  if (!listening) return
  listening = false
  window.removeEventListener('resize', close)
  window.removeEventListener('scroll', close, true)
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-40 cursor-default"
      aria-hidden="true"
      @click="close"
      @contextmenu.prevent="close"
    />
    <div
      v-if="open"
      ref="menuRef"
      role="menu"
      tabindex="-1"
      class="fixed z-50 rounded-md border border-line bg-surface py-1 text-xs shadow-lg outline-none"
      :style="{
        left: `${position.left}px`,
        top: `${position.top}px`,
        width: `${props.width}px`,
      }"
      @keydown="onKeydown"
    >
      <button
        v-for="item in items"
        :key="item.id"
        type="button"
        role="menuitem"
        :disabled="item.disabled"
        :aria-disabled="item.disabled ? 'true' : undefined"
        class="flex w-full items-center justify-between gap-3 px-3 py-1.5 text-left transition disabled:cursor-default disabled:opacity-40"
        :class="
          item.danger
            ? 'text-danger/80 hover:bg-danger-soft hover:text-danger'
            : 'text-ink/70 hover:bg-surface-muted hover:text-ink'
        "
        @click="selectItem(item)"
      >
        <span>{{ item.label }}</span>
        <span v-if="item.shortcut" class="text-[10px] text-ink/30">{{ item.shortcut }}</span>
      </button>
    </div>
  </Teleport>
</template>
