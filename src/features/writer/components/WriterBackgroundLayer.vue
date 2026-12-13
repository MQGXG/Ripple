<script setup lang="ts">
defineOptions({ inheritAttrs: false })

defineProps<{
  layerStyle: Record<string, string | undefined> | null
}>()
</script>

<template>
  <div
    v-if="layerStyle"
    class="writer-background-layer pointer-events-none absolute inset-0"
    :style="layerStyle"
    aria-hidden="true"
  ></div>
</template>
