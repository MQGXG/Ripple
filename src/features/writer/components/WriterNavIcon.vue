<script setup lang="ts">
defineProps<{
  name:
    | 'back'
    | 'toc'
    | 'search'
    | 'find'
    | 'history'
    | 'font'
    | 'tidy'
    | 'more'
    | 'trash'
    | 'folder-move'
    | 'format'
    | 'plus'
    | 'edit'
    | 'close'
    | 'chevron-right'
}>()
</script>

<template>
  <svg
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.9"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
    class="h-4 w-4 shrink-0"
  >
    <template v-if="name === 'back'">
      <path d="m14.5 6-6 6 6 6" />
    </template>

    <template v-else-if="name === 'toc'">
      <rect x="3.5" y="4.5" width="17" height="15" rx="2" />
      <path d="M9 4.5v15" />
      <path d="M12 9h5M12 12h5M12 15h3" />
    </template>

    <template v-else-if="name === 'search'">
      <path d="M13.5 4.5H6A1.5 1.5 0 0 0 4.5 6v12A1.5 1.5 0 0 0 6 19.5h4" />
      <path d="M7.5 8.5h5M7.5 12h3" />
      <circle cx="15.5" cy="15.5" r="3.5" />
      <path d="m18 18 2.5 2.5" />
    </template>

    <template v-else-if="name === 'find'">
      <circle cx="10.5" cy="10.5" r="5.5" />
      <path d="m14.5 14.5 4 4" />
      <path d="M8 10.5h5" />
      <path d="m11 8.5 2 2-2 2" />
    </template>

    <template v-else-if="name === 'history'">
      <path d="M3.5 12a8.5 8.5 0 1 0 2.6-6.1L3.5 8.5" />
      <path d="M3.5 3.5v5h5" />
      <path d="M12 7.5v5l3 2" />
    </template>

    <template v-else-if="name === 'font'">
      <path d="M4.5 7V5h15v2" />
      <path d="M12 5v14" />
      <path d="M9 19h6" />
    </template>

    <template v-else-if="name === 'tidy'">
      <path d="M4 6h16" />
      <path d="M4 12h10" />
      <path d="M4 18h13" />
    </template>

    <template v-else-if="name === 'more'">
      <path d="M5 12h.01M12 12h.01M19 12h.01" stroke-width="2.6" />
    </template>

    <template v-else-if="name === 'folder-move'">
      <path d="M3.5 7.5A1.5 1.5 0 0 1 5 6h4.2l2 2h7.3a1.5 1.5 0 0 1 1.5 1.5v8.5a1.5 1.5 0 0 1-1.5 1.5H5a1.5 1.5 0 0 1-1.5-1.5z" />
      <path d="M11 12h4" />
      <path d="m13 10 2 2-2 2" />
    </template>

    <template v-else-if="name === 'format'">
      <path d="M4 18 7.8 6l3.8 12" />
      <path d="M5.4 14h4.8" />
      <path d="M20 18v-5.2a2.6 2.6 0 0 0-5.2 0" />
      <path d="M20 13.6h-2.4a2.2 2.2 0 1 0 0 4.4H20" />
    </template>

    <template v-else-if="name === 'plus'">
      <path d="M12 5v14M5 12h14" />
    </template>

    <template v-else-if="name === 'edit'">
      <path d="m14 5 5 5" />
      <path d="M4 20l1-4L15 6a2 2 0 0 1 3 0 2 2 0 0 1 0 3L8 19l-4 1Z" />
    </template>

    <template v-else-if="name === 'close'">
      <path d="M6 6l12 12M18 6 6 18" />
    </template>

    <template v-else-if="name === 'chevron-right'">
      <path d="m9 6 6 6-6 6" />
    </template>

    <template v-else>
      <path d="M4 7h16" />
      <path d="M9.5 7V5h5v2" />
      <path d="m6 7 1 13h10l1-13" />
      <path d="M10 11v5M14 11v5" />
    </template>
  </svg>
</template>
