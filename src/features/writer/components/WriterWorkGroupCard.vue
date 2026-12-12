<script setup lang="ts">
import { computed } from 'vue'

import ContextMenu from '@/components/ui/ContextMenu.vue'
import { useContextMenu, type ContextMenuItem } from '@/components/ui/useContextMenu'
import type { WriterWorkGroup } from '@/types/app'

const props = defineProps<{
  group: WriterWorkGroup
  count: number
}>()

const emit = defineEmits<{
  open: [id: string]
  rename: [group: WriterWorkGroup]
  hide: [group: WriterWorkGroup]
  dissolve: [group: WriterWorkGroup]
}>()

const menu = useContextMenu()

const menuItems = computed<ContextMenuItem[]>(() => [
  { id: 'hide', label: props.group.hiddenAt ? '取消隐藏' : '隐藏分组' },
  { id: 'rename', label: '修改分组' },
  { id: 'dissolve', label: '解散分组', danger: true },
])

function openMenuAt(event: MouseEvent) {
  menu.openAt(event, menuItems.value)
}

function openMenuFromButton(event: MouseEvent) {
  menu.openFromElement(event, menuItems.value, { right: 8, below: 4 })
}

function onMenuSelect(id: string) {
  if (id === 'hide') emit('hide', props.group)
  if (id === 'rename') emit('rename', props.group)
  if (id === 'dissolve') emit('dissolve', props.group)
}
</script>

<template>
  <article class="relative [contain-intrinsic-size:auto_320px] [content-visibility:auto]" @contextmenu.prevent="openMenuAt">
    <div
      class="group relative aspect-[3/4] overflow-hidden rounded-md border border-line bg-surface"
    >
      <button
        type="button"
        class="absolute inset-0 flex h-full w-full flex-col justify-between bg-surface-muted p-3 text-left"
        :title="group.name"
        @click="emit('open', group.id)"
      >
        <span class="text-[9px] tracking-[0.32em] text-ink/30">GROUP</span>
        <span class="flex flex-1 items-center justify-center">
          <span
            class="font-display max-h-full overflow-hidden text-[1.4rem] leading-tight tracking-[0.18em] text-ink"
            style="writing-mode: vertical-rl"
          >
            {{ group.name }}
          </span>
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

    <ContextMenu
      :open="menu.open.value"
      :x="menu.x.value"
      :y="menu.y.value"
      :items="menuItems"
      :width="128"
      @select="onMenuSelect"
      @close="menu.close"
    />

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
