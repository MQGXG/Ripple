<script setup lang="ts">
import { computed } from 'vue'

import ContextMenu from '@/components/ui/ContextMenu.vue'
import { useContextMenu, type ContextMenuItem } from '@/components/ui/useContextMenu'
import WriterNavIcon from '@/features/writer/components/WriterNavIcon.vue'
import type { WriterWorkGroup } from '@/types/app'

const props = defineProps<{
  group: WriterWorkGroup
  count: number
  active?: boolean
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
  <div
    class="inline-flex shrink-0 items-center rounded-full border transition"
    :class="
      active
        ? 'border-accent/40 bg-accent/10 text-accent'
        : 'border-line text-ink/60 hover:border-accent/30 hover:text-ink'
    "
    :data-group-id="group.id"
  >
    <button
      type="button"
      class="ui-numeric flex min-w-0 items-center gap-1.5 rounded-l-full px-3 py-1.5 text-xs"
      :aria-pressed="active"
      :title="group.name"
      @click="emit('open', group.id)"
      @contextmenu.prevent="openMenuAt"
    >
      <span class="max-w-[10rem] truncate">{{ group.name }}</span>
      <span v-if="group.hiddenAt" class="text-[10px] text-ink/35">隐藏</span>
      <span
        class="text-[11px] tabular-nums"
        :class="active ? 'text-accent/70' : 'text-ink/35'"
      >
        {{ count }}
      </span>
    </button>
    <button
      type="button"
      class="mr-1 flex h-6 w-6 items-center justify-center rounded-full text-ink/35 transition hover:bg-surface-muted hover:text-ink"
      :title="`${group.name} 分组操作`"
      :aria-label="`${group.name} 分组操作`"
      @click.stop="openMenuFromButton"
    >
      <WriterNavIcon name="more" class="h-3.5 w-3.5" />
    </button>

    <ContextMenu
      :open="menu.open.value"
      :x="menu.x.value"
      :y="menu.y.value"
      :items="menuItems"
      :width="128"
      @select="onMenuSelect"
      @close="menu.close"
    />
  </div>
</template>
