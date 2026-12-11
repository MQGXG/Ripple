<script setup lang="ts">
withDefaults(defineProps<{ padded?: boolean; interactive?: boolean }>(), {
  padded: true,
  interactive: false,
})
</script>

<template>
  <div
    class="ui-surface border border-line bg-surface/60"
    :class="[padded ? 'p-5' : '', interactive ? 'ui-surface-interactive' : '']"
  >
    <slot />
  </div>
</template>
