<script setup lang="ts">
import { RouterLink } from 'vue-router'
import Button from '@/components/ui/Button.vue'
import { buttonVariants } from '@/components/ui/buttonStyles'

defineProps<{
  companion: boolean
  detached: boolean
  loading: boolean
  chromeVisible: boolean
  title: string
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
    class="absolute inset-x-0 top-0 z-30 flex items-center border-b border-line bg-canvas/95 shadow-sm backdrop-blur transition-all duration-300"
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
      <Button variant="ghost" size="xs" :disabled="loading" @click="emit('settings')"> Aa </Button>
      <Button variant="ghost" size="xs" :disabled="loading" @click="emit('more')">更多</Button>
      <Button variant="ghost" size="xs" :disabled="loading" @click="emit('dock')">收回</Button>
    </template>
    <template v-else>
      <RouterLink v-if="!detached" to="/library" :class="buttonVariants('ghost', 'xs')">
        ← 书库
      </RouterLink>
      <Button v-else variant="ghost" size="xs" :disabled="loading" @click="emit('dock')">
        收回主窗
      </Button>
      <span class="min-w-0 flex-1 truncate text-sm font-medium">
        {{ title || '阅读' }}
      </span>
      <Button variant="ghost" size="xs" :disabled="loading" @click="emit('sidebar')"> 侧栏 </Button>
      <Button variant="ghost" size="xs" :disabled="loading" @click="emit('search')"> 搜索 </Button>
      <Button variant="ghost" size="xs" :disabled="loading" @click="emit('settings')"> Aa </Button>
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
        上色
      </Button>
      <Button variant="ghost" size="xs" :disabled="loading" @click="emit('more')"> 更多 </Button>
      <Button
        variant="ghost"
        size="xs"
        :disabled="loading"
        :aria-label="chromePinned ? '取消固定工具栏' : '固定工具栏'"
        @click="emit('pin')"
      >
        {{ chromePinned ? '已固定' : '固定' }}
      </Button>
    </template>
  </header>
</template>
