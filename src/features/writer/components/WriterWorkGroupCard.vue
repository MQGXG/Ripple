<script setup lang="ts">
import { ref } from 'vue'

import type { WriterWorkGroup } from '@/types/app'

defineProps<{
  group: WriterWorkGroup
  count: number
}>()

const emit = defineEmits<{
  open: [id: string]
  rename: [group: WriterWorkGroup]
  hide: [group: WriterWorkGroup]
  dissolve: [group: WriterWorkGroup]
}>()

const menuOpen = ref(false)
const menuPosition = ref({ left: 0, top: 0 })

function setMenuPosition(clientX: number, clientY: number) {
  menuPosition.value = {
    left: Math.max(8, Math.min(clientX, window.innerWidth - 152)),
    top: Math.max(8, Math.min(clientY, window.innerHeight - 160)),
  }
}

function openMenuAt(event: MouseEvent) {
  event.preventDefault()
  setMenuPosition(event.clientX, event.clientY)
  menuOpen.value = true
}

function openMenuFromButton(event: MouseEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  setMenuPosition(rect.right - 8, rect.bottom + 4)
  menuOpen.value = true
}
</script>

<template>
  <article class="relative" @contextmenu.prevent="openMenuAt">
    <div class="group relative aspect-[3/4] overflow-hidden rounded-md border border-line bg-surface">
      <button
        type="button"
        class="absolute inset-0 flex h-full w-full flex-col justify-between bg-surface-muted p-3 text-left"
        :title="group.name"
        @click="emit('open', group.id)"
      >
        <span class="text-[9px] tracking-[0.32em] text-ink/30">GROUP</span>
        <span class="flex flex-1 items-center justify-center">
          <span class="writer-work-cover-title">{{ group.name }}</span>
        </span>
        <span class="text-right text-[10px] text-ink/40">{{ count }} 部作品</span>
        <span
          class="pointer-events-none absolute inset-0 rounded-md ring-1 ring-inset ring-transparent transition group-hover:ring-accent/40"
        />
      </button>

      <span
        v-if="group.hiddenAt"
        class="absolute left-1.5 top-1.5 rounded bg-surface/85 px-1.5 py-0.5 text-[10px] text-ink/50"
      >
        已隐藏
      </span>

      <button
        type="button"
        class="absolute right-1.5 top-1.5 z-20 flex h-6 w-6 items-center justify-center rounded bg-surface/80 text-sm text-ink/50 opacity-0 transition hover:bg-surface hover:text-ink group-hover:opacity-100 group-focus-within:opacity-100"
        title="分组操作"
        @click.stop="openMenuFromButton"
      >
        ⋯
      </button>
    </div>

    <Teleport to="body">
      <button
        v-if="menuOpen"
        type="button"
        class="fixed inset-0 z-40 cursor-default"
        aria-label="关闭菜单"
        @click="menuOpen = false"
      />
      <div
        v-if="menuOpen"
        class="fixed z-50 w-32 rounded-md border border-line bg-surface py-1 text-xs shadow-lg"
        :style="{ left: `${menuPosition.left}px`, top: `${menuPosition.top}px` }"
      >
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="menuOpen = false; emit('hide', group)"
        >
          {{ group.hiddenAt ? '取消隐藏' : '隐藏分组' }}
        </button>
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="menuOpen = false; emit('rename', group)"
        >
          修改分组
        </button>
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-danger/80 transition hover:bg-danger-soft hover:text-danger"
          @click="menuOpen = false; emit('dissolve', group)"
        >
          解散分组
        </button>
      </div>
    </Teleport>

    <button
      type="button"
      class="mt-2 block w-full text-center"
      :title="group.name"
      @click="emit('open', group.id)"
    >
      <span class="block truncate text-sm font-medium text-ink">{{ group.name }}</span>
      <span class="mt-0.5 block text-xs text-ink/45">{{ count }} 部作品</span>
    </button>
  </article>
</template>
