<script setup lang="ts">
import { computed, ref } from 'vue'

import { libraryAssetUrl } from '@/services/ipc/assets'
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

const menuOpen = ref(false)
const menuPosition = ref({ left: 0, top: 0 })

const coverUrl = computed(() =>
  props.work.coverPath ? libraryAssetUrl(props.work.coverPath) : null,
)

function activate() {
  if (props.selectMode) {
    emit('toggleSelect', props.work.id)
    return
  }

  if (props.deleted) return
  emit('open', props.work.id)
}

function setMenuPosition(clientX: number, clientY: number) {
  menuPosition.value = {
    left: Math.max(8, Math.min(clientX, window.innerWidth - 168)),
    top: Math.max(8, Math.min(clientY, window.innerHeight - 220)),
  }
}

function openMenuAt(event: MouseEvent) {
  if (props.deleted || props.selectMode) return
  event.preventDefault()
  setMenuPosition(event.clientX, event.clientY)
  menuOpen.value = true
}

function openMenuFromButton(event: MouseEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  setMenuPosition(rect.right - 8, rect.bottom + 4)
  menuOpen.value = true
}

function formatCount(value: number): string {
  return value.toLocaleString('zh-CN')
}
</script>

<template>
  <article class="relative" @contextmenu.prevent="openMenuAt">
    <div
      class="group relative aspect-[3/4] overflow-hidden rounded-md border bg-surface transition"
      :class="
        selected && selectMode
          ? 'border-accent ring-2 ring-accent/30'
          : 'border-line'
      "
    >
      <button
        type="button"
        class="absolute inset-0 h-full w-full"
        :title="work.title"
        @click="activate"
      >
        <img
          v-if="coverUrl"
          :src="coverUrl"
          :alt="work.title"
          class="h-full w-full object-cover"
        />
        <span
          v-else
          class="writer-work-cover flex h-full flex-col justify-between bg-surface-muted p-3"
        >
          <span class="text-[9px] tracking-[0.32em] text-ink/30">RIPPLE</span>
          <span class="flex flex-1 items-center justify-center">
            <span class="writer-work-cover-title">{{ work.title }}</span>
          </span>
          <span class="truncate text-right text-[10px] text-ink/40">
            {{ work.author || '未署名' }}
          </span>
        </span>
        <span
          class="pointer-events-none absolute inset-0 rounded-md ring-1 ring-inset ring-transparent transition group-hover:ring-accent/40"
        />
      </button>

      <div
        class="pointer-events-none absolute inset-0 z-10 flex flex-col justify-center gap-1.5 bg-canvas/90 p-4 text-[11px] leading-relaxed text-ink/75 opacity-0 backdrop-blur-[1px] transition group-hover:opacity-100 group-focus-within:opacity-100"
      >
        <p>卷：<strong class="font-medium text-ink">{{ work.volumeCount }}</strong> 卷</p>
        <p>章：<strong class="font-medium text-ink">{{ work.chapterCount }}</strong> 章</p>
        <p>
          总字数：<strong class="font-medium text-ink">{{ formatCount(work.wordCount) }}</strong>
        </p>
        <p>
          正文字数：<strong class="font-medium text-ink">{{ formatCount(work.wordCount) }}</strong>
        </p>
      </div>

      <span
        v-if="work.hiddenAt && !deleted"
        class="absolute left-1.5 top-1.5 z-20 rounded bg-surface/85 px-1.5 py-0.5 text-[10px] text-ink/50"
      >
        已隐藏
      </span>

      <span
        v-if="selectMode && !deleted"
        class="pointer-events-none absolute right-1.5 top-1.5 flex h-5 w-5 items-center justify-center rounded-full border text-[11px]"
        :class="
          selected
            ? 'border-accent bg-accent text-on-accent'
            : 'border-line bg-surface/85 text-transparent'
        "
      >
        ✓
      </span>

      <button
        v-if="!deleted && !selectMode"
        type="button"
        class="absolute right-1.5 top-1.5 z-20 flex h-6 w-6 items-center justify-center rounded bg-surface/80 text-sm text-ink/50 opacity-0 transition hover:bg-surface hover:text-ink group-hover:opacity-100 group-focus-within:opacity-100"
        title="作品操作"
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
        class="fixed z-50 w-36 rounded-md border border-line bg-surface py-1 text-xs shadow-lg"
        :style="{ left: `${menuPosition.left}px`, top: `${menuPosition.top}px` }"
      >
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="menuOpen = false; emit('hide', work)"
        >
          {{ work.hiddenAt ? '取消隐藏' : '隐藏作品' }}
        </button>
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="menuOpen = false; emit('edit', work)"
        >
          修改信息
        </button>
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="menuOpen = false; emit('moveGroup', work)"
        >
          移动到分组
        </button>
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="menuOpen = false; emit('export', work)"
        >
          导出书籍
        </button>
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-danger/80 transition hover:bg-danger-soft hover:text-danger"
          @click="menuOpen = false; emit('remove', work)"
        >
          移入回收站
        </button>
      </div>
    </Teleport>

    <button
      type="button"
      class="mt-2 block w-full text-center"
      :title="work.title"
      @click="activate"
    >
      <span class="block truncate text-sm font-medium text-ink">{{ work.title }}</span>
      <span class="mt-0.5 block truncate text-xs text-ink/45">
        {{ work.author || '未署名' }}
      </span>
    </button>

    <p v-if="groupName" class="mt-1 text-center text-[10px] text-ink/35">
      {{ groupName }}
    </p>

    <div v-if="deleted" class="mt-1.5 flex justify-center gap-2">
      <button
        type="button"
        class="rounded px-2 py-0.5 text-xs text-accent transition hover:bg-surface-muted"
        @click="emit('restore', work.id)"
      >
        恢复
      </button>
      <button
        type="button"
        class="rounded px-2 py-0.5 text-xs text-danger/80 transition hover:bg-danger-soft hover:text-danger"
        @click="emit('purge', work)"
      >
        彻底删除
      </button>
    </div>
  </article>
</template>
