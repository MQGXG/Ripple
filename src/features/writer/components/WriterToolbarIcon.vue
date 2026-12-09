<script setup lang="ts">
defineProps<{
  name:
    | 'bullet-list'
    | 'ordered-list'
    | 'blockquote'
    | 'code'
    | 'link'
    | 'unlink'
    | 'image'
    | 'divider'
    | 'undo'
    | 'redo'
    | 'clear-format'
    | 'align-left'
    | 'align-center'
    | 'align-right'
    | 'table'
}>()
</script>

<template>
  <svg
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.8"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
    class="h-[18px] w-[18px] shrink-0"
  >
    <template v-if="name === 'bullet-list'">
      <path d="M9 6h11M9 12h11M9 18h11" />
      <path d="M4.5 6h.01M4.5 12h.01M4.5 18h.01" stroke-width="2.6" />
    </template>

    <template v-else-if="name === 'ordered-list'">
      <path d="M10 6h11M10 12h11M10 18h11" />
      <path d="M4 6h1v4" />
      <path d="M4 10h2" />
      <path d="M6 18H4c0-1 2-2 2-3s-1-1.5-2-1" />
    </template>

    <template v-else-if="name === 'blockquote'">
      <path d="M5 5v14" />
      <path d="M9 8h10M9 12h10M9 16h7" />
    </template>

    <template v-else-if="name === 'code'">
      <path d="m8 8-4 4 4 4" />
      <path d="m16 8 4 4-4 4" />
      <path d="m13.5 5-3 14" />
    </template>

    <template v-else-if="name === 'link'">
      <path d="M10.5 13.5a4 4 0 0 0 5.7 0l2.3-2.3a4 4 0 0 0-5.7-5.7l-1.3 1.3" />
      <path d="M13.5 10.5a4 4 0 0 0-5.7 0l-2.3 2.3a4 4 0 0 0 5.7 5.7l1.3-1.3" />
    </template>

    <template v-else-if="name === 'unlink'">
      <path d="M10.5 13.5a4 4 0 0 0 5.7 0l2.3-2.3a4 4 0 0 0-5.7-5.7l-1.3 1.3" />
      <path d="M13.5 10.5a4 4 0 0 0-5.7 0l-2.3 2.3a4 4 0 0 0 5.7 5.7l1.3-1.3" />
      <path d="m5 5 14 14" />
    </template>

    <template v-else-if="name === 'image'">
      <rect x="3.5" y="4.5" width="17" height="15" rx="2" />
      <circle cx="8.5" cy="9.5" r="1.5" />
      <path d="m4.5 17.5 4.5-4 3.5 3 2.5-2 4.5 4.5" />
    </template>

    <template v-else-if="name === 'divider'">
      <path d="M4 12h16" stroke-width="2.2" />
    </template>

    <template v-else-if="name === 'clear-format'">
      <path d="M5 6h10" />
      <path d="M10 6v12" />
      <path d="m15.5 13.5 5 5" />
      <path d="m20.5 13.5-5 5" />
    </template>

    <template v-else-if="name === 'table'">
      <rect x="3.5" y="4.5" width="17" height="15" rx="1.5" />
      <path d="M3.5 9.5h17M3.5 14.5h17M9 4.5v15M15 4.5v15" />
    </template>

    <template v-else-if="name === 'align-left'">
      <path d="M4 6h16M4 10h10M4 14h16M4 18h7" />
    </template>

    <template v-else-if="name === 'align-center'">
      <path d="M4 6h16M7 10h10M4 14h16M8.5 18h7" />
    </template>

    <template v-else-if="name === 'align-right'">
      <path d="M4 6h16M10 10h10M4 14h16M13 18h7" />
    </template>

    <template v-else-if="name === 'undo'">
      <path d="M9 14 4 9l5-5" />
      <path d="M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5v0a5.5 5.5 0 0 1-5.5 5.5H11" />
    </template>

    <template v-else>
      <path d="m15 14 5-5-5-5" />
      <path d="M20 9H9.5A5.5 5.5 0 0 0 4 14.5v0A5.5 5.5 0 0 0 9.5 20H13" />
    </template>
  </svg>
</template>
