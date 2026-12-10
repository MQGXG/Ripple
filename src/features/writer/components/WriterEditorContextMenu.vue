<script setup lang="ts">
import ContextMenu from '@/components/ui/ContextMenu.vue'
import type { useContextMenu } from '@/components/ui/useContextMenu'

type EditorMenu = ReturnType<typeof useContextMenu>

const { menu } = defineProps<{ menu: EditorMenu }>()
const emit = defineEmits<{ select: [id: string] }>()
</script>

<template>
  <ContextMenu
    :open="menu.open.value"
    :x="menu.x.value"
    :y="menu.y.value"
    :items="menu.items.value"
    :width="168"
    @select="emit('select', $event)"
    @close="menu.close"
  />
</template>
