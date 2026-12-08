<script setup lang="ts">
defineProps<{
  name:
    | 'home'
    | 'read'
    | 'write'
    | 'stats'
    | 'search'
    | 'tasks'
    | 'settings'
    | 'zhiwei'
    | 'collapse'
    | 'expand'
    | 'hide'
    | 'show'
}>()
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
    <template v-if="name === 'home'">
      <path d="m3.5 11 8.5-7 8.5 7" />
      <path d="M6 9.5V20h12V9.5" />
      <path d="M10 20v-5h4v5" />
    </template>
    <template v-else-if="name === 'read'">
      <path d="M4.5 5.5h5.2c1.3 0 2.3.7 2.3 1.8v11.2c0-1.1-1-1.8-2.3-1.8H4.5V5.5Z" />
      <path d="M19.5 5.5h-5.2c-1.3 0-2.3.7-2.3 1.8v11.2c0-1.1 1-1.8 2.3-1.8h5.2V5.5Z" />
    </template>
    <template v-else-if="name === 'write'">
      <path d="m14.5 5.5 4 4" />
      <path d="M4 20l1.2-4.2L15.8 5.2a1.6 1.6 0 0 1 2.3 0l.7.7a1.6 1.6 0 0 1 0 2.3L8.2 18.8 4 20Z" />
    </template>
    <template v-else-if="name === 'search'">
      <circle cx="11" cy="11" r="6.5" />
      <path d="m16 16 4 4" />
    </template>
    <template v-else-if="name === 'stats'">
      <path d="M4 20h16" />
      <path d="M6.5 20v-6" />
      <path d="M11 20V9" />
      <path d="M15.5 20v-9" />
      <path d="M20 20V5" />
    </template>
    <template v-else-if="name === 'tasks'">
      <path d="M9 6h10" />
      <path d="M9 12h10" />
      <path d="M9 18h10" />
      <path d="m4 6 1 1 2-2" />
      <path d="m4 12 1 1 2-2" />
      <path d="m4 18 1 1 2-2" />
    </template>
    <template v-else-if="name === 'settings'">
      <circle cx="12" cy="12" r="3" />
      <path d="M19 12a7 7 0 0 0-.1-1l2-1.5-2-3.4-2.3 1a7 7 0 0 0-1.7-1L14.5 3h-5l-.4 2.6a7 7 0 0 0-1.7 1l-2.3-1-2 3.4L5.1 11a7 7 0 0 0 0 2l-2 1.5 2 3.4 2.3-1a7 7 0 0 0 1.7 1l.4 2.6h5l.4-2.6a7 7 0 0 0 1.7-1l2.3 1 2-3.4-2-1.5c.1-.3.1-.7.1-1Z" />
    </template>
    <template v-else-if="name === 'zhiwei'">
      <path d="M12 4.5 13.4 9l4.6 1.4-4.6 1.4L12 16.5l-1.4-4.7L6 10.4 10.6 9 12 4.5Z" />
      <path d="M18.5 15.5 19.2 18l2.3.7-2.3.7-.7 2.1-.7-2.1-2.3-.7 2.3-.7.7-2.5Z" />
    </template>
    <template v-else-if="name === 'collapse'">
      <path d="M4 5v14" />
      <path d="m14 8-4 4 4 4" />
      <path d="M20 5v14" />
    </template>
    <template v-else-if="name === 'expand'">
      <path d="M4 5v14" />
      <path d="m10 8 4 4-4 4" />
      <path d="M20 5v14" />
    </template>
    <template v-else-if="name === 'hide'">
      <rect x="3.5" y="5" width="17" height="14" rx="2" />
      <path d="M9 5v14" />
      <path d="m15 9-3 3 3 3" />
    </template>
    <template v-else>
      <path d="M4 7h16" />
      <path d="M4 12h16" />
      <path d="M4 17h16" />
    </template>
  </svg>
</template>
