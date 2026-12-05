<script setup lang="ts">
import { computed } from 'vue'
import { buttonVariants, type ButtonSize, type ButtonVariant } from '@/components/ui/buttonStyles'

const props = withDefaults(
  defineProps<{
    variant?: ButtonVariant
    size?: ButtonSize
    type?: 'button' | 'submit' | 'reset'
    disabled?: boolean
  }>(),
  {
    variant: 'primary',
    size: 'md',
    type: 'button',
    disabled: false,
  },
)

const classes = computed(() => buttonVariants(props.variant, props.size))
</script>

<template>
  <button :type="type" :disabled="disabled" :class="classes">
    <slot />
  </button>
</template>
