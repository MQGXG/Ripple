<script setup lang="ts">
import { computed } from 'vue'

import ContextMenu from '@/components/ui/ContextMenu.vue'
import { useContextMenu, type ContextMenuItem } from '@/components/ui/useContextMenu'
import WriterWorkCover from '@/features/writer/components/WriterWorkCover.vue'
import WriterNavIcon from '@/features/writer/components/WriterNavIcon.vue'
import type { WriterWork } from '@/types/app'

const props = defineProps<{
  work: WriterWork
  deleted?: boolean
  groupName?: string | null
  selectMode?: boolean
  selected?: boolean
}>()

const emit = defineEmits<{
  open: [id: string]
  edit: [work: WriterWork]
  remove: [work: WriterWork]
  restore: [id: string]
  purge: [work: WriterWork]
  hide: [work: WriterWork]
  export: [work: WriterWork]
  moveGroup: [work: WriterWork]
  toggleSelect: [id: string]
}>()

const menu = useContextMenu()

const menuItems = computed<ContextMenuItem[]>(() => [
  { id: 'hide', label: props.work.hiddenAt ? '取消隐藏' : '隐藏作品' },
  { id: 'edit', label: '修改信息' },
  { id: 'moveGroup', label: '移动到分组' },
  { id: 'export', label: '导出书籍' },
  { id: 'remove', label: '移入回收站', danger: true },
])

function activate() {
  if (props.selectMode) {
    emit('toggleSelect', props.work.id)
    return
  }

  if (props.deleted) return
  emit('open', props.work.id)
}

function openMenuAt(event: MouseEvent) {
  if (props.deleted || props.selectMode) return
  menu.openAt(event, menuItems.value)
}

function openMenuFromButton(event: MouseEvent) {
  if (props.deleted || props.selectMode) return
  menu.openFromElement(event, menuItems.value, { right: 8, below: 4 })
}

function onMenuSelect(id: string) {
  if (id === 'hide') emit('hide', props.work)
  if (id === 'edit') emit('edit', props.work)
  if (id === 'moveGroup') emit('moveGroup', props.work)
  if (id === 'export') emit('export', props.work)
  if (id === 'remove') emit('remove', props.work)
}

function formatCount(value: number): string {
  return value.toLocaleString('zh-CN')
}

function formatDate(value: string): string {
  const date = new Date(value)
  return Number.isNaN(date.getTime())
    ? value
    : date.toLocaleDateString('zh-CN', { month: '2-digit', day: '2-digit' })
}
</script>

<template>
  <article
    class="group relative flex items-center gap-3 rounded-xl border border-line bg-surface px-3 py-2.5 shadow-sm transition hover:border-accent/35 hover:bg-surface-muted/30 [contain-intrinsic-size:auto_84px] [content-visibility:auto]"
    @contextmenu.prevent="openMenuAt"
  >
    <span
      v-if="selectMode && !deleted"
      class="pointer-events-none flex h-5 w-5 shrink-0 items-center justify-center rounded-full border text-[11px]"
      :class="
        selected
          ? 'border-accent bg-accent text-on-accent'
          : 'border-line bg-surface/85 text-transparent'
      "
    >
      ✓
    </span>

    <button
      type="button"
      class="h-16 w-12 shrink-0 overflow-hidden rounded-[2px]"
      :title="work.title"
      @click="activate"
    >
      <WriterWorkCover
        :title="work.title"
        :author="work.author"
        :cover-path="work.coverPath"
        compact
      />
    </button>

    <button type="button" class="min-w-0 flex-1 text-left" @click="activate">
      <span class="flex items-center gap-1.5">
        <span class="truncate text-sm font-medium text-ink">{{ work.title }}</span>
        <span
          v-if="work.hiddenAt && !deleted"
          class="shrink-0 rounded bg-surface-muted px-1.5 py-0.5 text-[10px] text-ink/50"
        >
          已隐藏
        </span>
      </span>
      <span class="mt-0.5 block truncate text-xs text-ink/45">
        {{ work.author || '未署名' }}
        <template v-if="groupName"> · {{ groupName }}</template>
      </span>
      <span class="mt-0.5 block truncate text-[11px] text-ink/40">
        {{ work.volumeCount }} 卷 · {{ work.chapterCount }} 章 ·
        {{ formatCount(work.wordCount) }} 字
        <template v-if="!deleted"> · 更新于 {{ formatDate(work.updatedAt) }}</template>
      </span>
    </button>

    <template v-if="deleted">
      <div class="flex shrink-0 items-center gap-1">
        <button
          type="button"
          class="rounded px-2 py-1 text-xs text-accent transition hover:bg-surface-muted"
          @click="emit('restore', work.id)"
        >
          恢复
        </button>
        <button
          type="button"
          class="rounded px-2 py-1 text-xs text-danger/80 transition hover:bg-danger-soft hover:text-danger"
          @click="emit('purge', work)"
        >
          彻底删除
        </button>
      </div>
    </template>

    <template v-else-if="!selectMode">
      <button
        type="button"
        class="shrink-0 rounded-md px-2 py-1 text-xs text-accent transition hover:bg-accent/10"
        @click.stop="emit('open', work.id)"
      >
        写作
      </button>
      <button
        type="button"
        class="flex h-7 w-7 shrink-0 items-center justify-center rounded-full text-ink/45 transition hover:bg-surface-muted hover:text-ink"
        title="作品操作"
        aria-label="作品操作"
        @click.stop="openMenuFromButton"
      >
        <WriterNavIcon name="more" class="h-4 w-4" />
      </button>
    </template>

    <ContextMenu
      :open="menu.open.value"
      :x="menu.x.value"
      :y="menu.y.value"
      :items="menuItems"
      :width="144"
      @select="onMenuSelect"
      @close="menu.close"
    />
  </article>
</template>
