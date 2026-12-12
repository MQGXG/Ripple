<script setup lang="ts">
import ReaderIcon from '@/features/reader/components/ReaderIcon.vue'
import type { ReaderIconName } from '@/features/reader/components/readerIconTypes'

defineProps<{
  label: string
  icon?: ReaderIconName
  description?: string
}>()
</script>

<template>
  <section class="rounded-xl border border-line/70 bg-surface/40 p-3">
    <header class="mb-2.5 flex items-start gap-2">
      <span
        v-if="icon"
        class="mt-0.5 flex h-5 w-5 shrink-0 items-center justify-center rounded bg-surface-muted text-ink/45"
      >
        <ReaderIcon :name="icon" class="h-3 w-3" />
      </span>
      <div class="min-w-0">
        <h3 class="text-[11px] font-medium tracking-wide text-ink/55">{{ label }}</h3>
        <p v-if="description" class="mt-0.5 text-[11px] leading-5 text-ink/35">
          {{ description }}
        </p>
      </div>
    </header>
    <slot />
  </section>
</template>
