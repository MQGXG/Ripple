<script setup lang="ts">
import { RouterLink } from 'vue-router'
import Button from '@/components/ui/Button.vue'
import { buttonVariants } from '@/components/ui/buttonStyles'
import ReaderIcon from '@/features/reader/components/ReaderIcon.vue'

defineProps<{
  companion: boolean
  detached: boolean
  loading: boolean
  chromeVisible: boolean
  title: string
  /** 主窗口的书名显示在自绘标题栏，顶栏不再重复；独立窗 / 伴读窗仍显示在这里。 */
  showTitle: boolean
  contentColorEnabled: boolean
  chromePinned: boolean
}>()

const emit = defineEmits<{
  chromeEnter: []
  chromeLeave: []
  reveal: []
  drag: [event: PointerEvent]
  settings: []
  more: []
  dock: []
  sidebar: []
  search: []
  coloring: []
  pin: []
}>()
</script>

<template>
  <header
    class="chrome-scope absolute inset-x-0 top-0 z-30 flex items-center border-b border-line bg-canvas/95 shadow-sm backdrop-blur transition-all duration-300"
    :class="[
      companion ? 'gap-1 px-2 py-1.5' : 'gap-3 px-4 py-2',
      companion || chromeVisible
        ? 'translate-y-0 opacity-100'
        : 'pointer-events-none -translate-y-full opacity-0',
    ]"
    @mouseenter="emit('chromeEnter')"
    @mouseleave="emit('chromeLeave')"
    @focusin="emit('reveal')"
    @pointerdown="emit('drag', $event)"
  >
    <template v-if="companion">
      <span class="min-w-0 flex-1 truncate text-xs font-medium">
        {{ title || '伴读' }}
      </span>
      <Button
        variant="ghost"
        size="xs"
        :disabled="loading"
        title="阅读设置"
        aria-label="阅读设置"
        @click="emit('settings')"
      >
        Aa
      </Button>
      <Button
        variant="ghost"
        size="xs"
        :disabled="loading"
        title="更多"
        aria-label="更多"
        @click="emit('more')"
      >
        <ReaderIcon name="more" />
      </Button>
      <Button
        variant="ghost"
        size="xs"
        :disabled="loading"
        title="收回"
        aria-label="收回"
        @click="emit('dock')"
      >
        <ReaderIcon name="dock" />
      </Button>
    </template>
    <template v-else>
      <RouterLink
        v-if="!detached"
        to="/library"
        :class="buttonVariants('ghost', 'xs')"
        title="返回书库"
        aria-label="返回书库"
      >
        <ReaderIcon name="arrow-left" />
      </RouterLink>
      <Button
        v-else
        variant="ghost"
        size="xs"
        :disabled="loading"
        title="收回主窗"
        aria-label="收回主窗"
        @click="emit('dock')"
      >
        <ReaderIcon name="dock" />
      </Button>
      <span v-if="showTitle" class="min-w-0 flex-1 truncate text-sm font-medium">
        {{ title || '阅读' }}
      </span>
      <span v-else class="min-w-0 flex-1" aria-hidden="true"></span>
      <Button
        variant="ghost"
        size="xs"
        :disabled="loading"
        title="侧栏"
        aria-label="侧栏"
        @click="emit('sidebar')"
      >
        <ReaderIcon name="sidebar" />
      </Button>
      <Button
        variant="ghost"
        size="xs"
        :disabled="loading"
        title="搜索本书"
        aria-label="搜索本书"
        @click="emit('search')"
      >
        <ReaderIcon name="search" />
      </Button>
      <Button
        variant="ghost"
        size="xs"
        :disabled="loading"
        title="阅读设置"
        aria-label="阅读设置"
        @click="emit('settings')"
      >
        Aa
      </Button>
      <Button
        variant="ghost"
        size="xs"
        :disabled="loading"
        :class="contentColorEnabled ? 'text-accent' : ''"
        title="内容上色"
        aria-label="内容上色"
        :aria-pressed="contentColorEnabled"
        @click="emit('coloring')"
      >
        <ReaderIcon name="palette" />
      </Button>
      <Button
        variant="ghost"
        size="xs"
        :disabled="loading"
        title="更多"
        aria-label="更多"
        @click="emit('more')"
      >
        <ReaderIcon name="more" />
      </Button>
      <Button
        variant="ghost"
        size="xs"
        :disabled="loading"
        :title="chromePinned ? '取消固定工具栏' : '固定工具栏'"
        :aria-label="chromePinned ? '取消固定工具栏' : '固定工具栏'"
        :aria-pressed="chromePinned"
        @click="emit('pin')"
      >
        <ReaderIcon name="pin" />
      </Button>
    </template>
  </header>
</template>
