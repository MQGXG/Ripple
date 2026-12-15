<script setup lang="ts">
import type { ReaderIconName } from './readerIconTypes'

defineProps<{
  name: ReaderIconName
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
    class="h-4 w-4 shrink-0"
  >
    <template v-if="name === 'close'">
      <path d="M6 6l12 12M18 6 6 18" />
    </template>
    <template v-else-if="name === 'chevron-down'">
      <path d="m6 9 6 6 6-6" />
    </template>
    <template v-else-if="name === 'chevron-left'">
      <path d="m15 6-6 6 6 6" />
    </template>
    <template v-else-if="name === 'chevron-right'">
      <path d="m9 6 6 6-6 6" />
    </template>
    <template v-else-if="name === 'minus'">
      <path d="M5 12h14" />
    </template>
    <template v-else-if="name === 'plus'">
      <path d="M12 5v14M5 12h14" />
    </template>
    <template v-else-if="name === 'play'">
      <path d="M8 5.5v13l11-6.5-11-6.5Z" fill="currentColor" stroke="none" />
    </template>
    <template v-else-if="name === 'pause'">
      <rect x="7" y="5" width="3.5" height="14" rx="1" fill="currentColor" stroke="none" />
      <rect x="13.5" y="5" width="3.5" height="14" rx="1" fill="currentColor" stroke="none" />
    </template>
    <template v-else-if="name === 'skip-back'">
      <path d="M6 5v14" />
      <path d="M19 6 10 12l9 6V6Z" fill="currentColor" stroke="none" />
    </template>
    <template v-else-if="name === 'skip-forward'">
      <path d="M18 5v14" />
      <path d="M5 6l9 6-9 6V6Z" fill="currentColor" stroke="none" />
    </template>
    <template v-else-if="name === 'settings'">
      <circle cx="12" cy="12" r="3" />
      <path
        d="M19 12a7 7 0 0 0-.1-1l2-1.5-2-3.4-2.3 1a7 7 0 0 0-1.7-1L14.5 3h-5l-.4 2.6a7 7 0 0 0-1.7 1l-2.3-1-2 3.4L5.1 11a7 7 0 0 0 0 2l-2 1.5 2 3.4 2.3-1a7 7 0 0 0 1.7 1l.4 2.6h5l.4-2.6a7 7 0 0 0 1.7-1l2.3 1 2-3.4-2-1.5c.1-.3.1-.7.1-1Z"
      />
    </template>
    <template v-else-if="name === 'arrow-left'">
      <path d="M19 12H5" />
      <path d="m11 6-6 6 6 6" />
    </template>
    <template v-else-if="name === 'dock'">
      <path d="M10 4H5a1 1 0 0 0-1 1v14a1 1 0 0 0 1 1h5" />
      <path d="M16 12H8" />
      <path d="m11 9-3 3 3 3" />
    </template>
    <template v-else-if="name === 'sidebar'">
      <rect x="3.5" y="5" width="17" height="14" rx="2" />
      <path d="M9 5v14" />
    </template>
    <template v-else-if="name === 'search'">
      <circle cx="11" cy="11" r="6.5" />
      <path d="m16 16 4 4" />
    </template>
    <template v-else-if="name === 'palette'">
      <path
        d="M12 3a9 9 0 1 0 0 18h1.4a1.6 1.6 0 0 0 0-3.2H13a1.9 1.9 0 0 1 0-3.8h2.6A5.4 5.4 0 0 0 21 8.6C21 5.5 16.9 3 12 3Z"
      />
      <circle cx="7.5" cy="12" r="1.1" fill="currentColor" stroke="none" />
      <circle cx="10" cy="7.8" r="1.1" fill="currentColor" stroke="none" />
      <circle cx="15" cy="7.8" r="1.1" fill="currentColor" stroke="none" />
    </template>
    <template v-else-if="name === 'more'">
      <circle cx="5" cy="12" r="1.3" fill="currentColor" stroke="none" />
      <circle cx="12" cy="12" r="1.3" fill="currentColor" stroke="none" />
      <circle cx="19" cy="12" r="1.3" fill="currentColor" stroke="none" />
    </template>
    <template v-else-if="name === 'pin'">
      <path d="M9 3h6" />
      <path d="M10 3v6l-3 3v2h10v-2l-3-3V3" />
      <path d="M12 14v7" />
    </template>
    <template v-else-if="name === 'copy'">
      <rect x="8" y="8" width="12" height="12" rx="2" />
      <path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2" />
    </template>
    <template v-else-if="name === 'quote'">
      <path d="M4 7h4v5H6c0 2.2 1.2 3.8 3 4.5" />
      <path d="M14 7h4v5h-2c0 2.2 1.2 3.8 3 4.5" />
    </template>
    <template v-else-if="name === 'highlight'">
      <path d="m14 5 5 5" />
      <path d="M4 20l1-4L15 6a2 2 0 0 1 3 0 2 2 0 0 1 0 3L8 19l-4 1Z" />
    </template>
    <template v-else-if="name === 'excerpt'">
      <path d="M6 4h12v16l-6-4-6 4V4Z" />
    </template>
    <template v-else-if="name === 'annotate'">
      <path d="M20 15a2 2 0 0 1-2 2H8l-4 3V6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v9Z" />
      <path d="M8 9h8" />
      <path d="M8 12h5" />
    </template>
    <template v-else-if="name === 'note'">
      <path d="M6 3h9l4 4v14H6V3Z" />
      <path d="M15 3v4h4" />
      <path d="M9 12h6" />
      <path d="M9 16h4" />
    </template>
    <template v-else-if="name === 'layout'">
      <path d="M4 6h16" />
      <path d="M4 12h11" />
      <path d="M4 18h7" />
      <path d="M18.5 10.5v7" />
    </template>
    <template v-else-if="name === 'font'">
      <path d="M4 6h8" />
      <path d="M8 6v12" />
      <path d="m14 18 3.5-8 3.5 8" />
      <path d="M15.2 15h4.6" />
    </template>
    <template v-else-if="name === 'book'">
      <path d="M4 5.5A2.5 2.5 0 0 1 6.5 3H12v17H6.5A2.5 2.5 0 0 0 4 22V5.5Z" />
      <path d="M20 5.5A2.5 2.5 0 0 0 17.5 3H12v17h5.5A2.5 2.5 0 0 1 20 22V5.5Z" />
    </template>
    <template v-else-if="name === 'image'">
      <rect x="3.5" y="4.5" width="17" height="15" rx="2" />
      <circle cx="8.5" cy="9.5" r="1.4" />
      <path d="m20.5 15-4.5-4.5L7 20" />
    </template>
    <template v-else-if="name === 'reset'">
      <path d="M4 4v6h6" />
      <path d="M5 10a8 8 0 1 1 1.6 6.4" />
    </template>
    <template v-else-if="name === 'check'">
      <path d="m5 12 4.5 4.5L19 7" />
    </template>
    <template v-else-if="name === 'ruler'">
      <rect x="3.5" y="8" width="17" height="8" rx="1.5" />
      <path d="M8 8v3" />
      <path d="M12 8v4" />
      <path d="M16 8v3" />
    </template>
    <template v-else-if="name === 'eye'">
      <path d="M2.5 12S6 6 12 6s9.5 6 9.5 6-3.5 6-9.5 6-9.5-6-9.5-6Z" />
      <circle cx="12" cy="12" r="2.5" />
    </template>
    <template v-else-if="name === 'align-left'">
      <path d="M4 6h16" />
      <path d="M4 10h10" />
      <path d="M4 14h16" />
      <path d="M4 18h8" />
    </template>
    <template v-else-if="name === 'align-justify'">
      <path d="M4 6h16" />
      <path d="M4 10h16" />
      <path d="M4 14h16" />
      <path d="M4 18h16" />
    </template>
    <template v-else-if="name === 'sun'">
      <circle cx="12" cy="12" r="4" />
      <path d="M12 2v2" />
      <path d="M12 20v2" />
      <path d="M4.9 4.9 6.3 6.3" />
      <path d="m17.7 17.7 1.4 1.4" />
      <path d="M2 12h2" />
      <path d="M20 12h2" />
      <path d="m4.9 19.1 1.4-1.4" />
      <path d="m17.7 6.3 1.4-1.4" />
    </template>
    <template v-else-if="name === 'moon'">
      <path d="M20 14.5A8.5 8.5 0 0 1 9.5 4 8.5 8.5 0 1 0 20 14.5Z" />
    </template>
    <template v-else-if="name === 'edit'">
      <path d="m14 5 5 5" />
      <path d="M4 20l1-4L15 6a2 2 0 0 1 3 0 2 2 0 0 1 0 3L8 19l-4 1Z" />
    </template>
    <template v-else-if="name === 'trash'">
      <path d="M4 7h16" />
      <path d="M9.5 7V5h5v2" />
      <path d="m6 7 1 13h10l1-13" />
      <path d="M10 11v5M14 11v5" />
    </template>
    <template v-else>
      <path d="M4 6h16M4 12h16M4 18h10" />
    </template>
  </svg>
</template>
