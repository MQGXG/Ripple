<script setup lang="ts">
import type { SearchResultKind } from '@/types/app'

defineProps<{ name: SearchResultKind }>()
</script>

<template>
  <svg
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.6"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
    class="h-4 w-4 shrink-0"
  >
    <template v-if="name === 'document'">
      <path d="M6 3.5h8l4 4V20H6V3.5Z" />
      <path d="M14 3.5v4h4" />
      <path d="M9 12h6M9 15.5h6" />
    </template>
    <template v-else-if="name === 'memo'">
      <rect x="4.5" y="4" width="15" height="16" rx="2" />
      <path d="M8 9h8M8 13h8M8 17h5" />
    </template>
    <template v-else-if="name === 'character'">
      <circle cx="12" cy="8" r="3.5" />
      <path d="M5 20c0-3.6 3.1-6 7-6s7 2.4 7 6" />
    </template>
    <template v-else-if="name === 'book'">
      <path d="M4.5 5.5h5.2c1.3 0 2.3.7 2.3 1.8v11.2c0-1.1-1-1.8-2.3-1.8H4.5V5.5Z" />
      <path d="M19.5 5.5h-5.2c-1.3 0-2.3.7-2.3 1.8v11.2c0-1.1 1-1.8 2.3-1.8h5.2V5.5Z" />
    </template>
    <template v-else-if="name === 'chapter'">
      <path d="M5 4.5v15" />
      <path d="M9 7h10M9 12h10M9 17h6" />
    </template>
    <template v-else-if="name === 'excerpt'">
      <path d="M10.5 7c-1.9 1.2-3 3-3 5.2h3v4.3H6.8" />
      <path d="M18 7c-1.9 1.2-3 3-3 5.2h3v4.3h-3.7" />
    </template>
    <template v-else>
      <path d="M5 4.5h9l5 5V20H5V4.5Z" />
      <path d="M14 4.5v5h5" />
      <path d="m9 15 1.2-2.8 4.3-4.3 1.6 1.6-4.3 4.3L9 15Z" />
    </template>
  </svg>
</template>
