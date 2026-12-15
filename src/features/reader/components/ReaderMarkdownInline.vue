<script setup lang="ts">
import type { MarkdownSegment } from '../services/markdownSegments'

const props = defineProps<{
  segments: MarkdownSegment[]
  highlightFill: (color: string | null) => string
}>()

function segmentClass(segment: MarkdownSegment): Array<string | false> {
  return [
    segment.style.bold && 'font-semibold',
    segment.style.italic && 'italic',
    segment.style.strike && 'line-through',
    segment.style.code && 'rounded-sm bg-surface px-1 py-0.5 font-mono text-[0.9em]',
    segment.style.link && 'text-accent underline underline-offset-2',
    segment.placeholder &&
      'rounded-sm border border-dashed border-line px-1.5 py-0.5 text-[0.9em] text-ink/55',
    segment.search && 'rounded-sm bg-accent/20',
  ]
}

function segmentStyle(segment: MarkdownSegment): Record<string, string> | undefined {
  return !segment.search && segment.color
    ? { backgroundColor: props.highlightFill(segment.color) }
    : undefined
}
</script>

<template>
  <template v-for="(segment, index) in segments" :key="index">
    <br v-if="segment.kind === 'break'" />
    <span
      v-else
      :class="segmentClass(segment)"
      :style="segmentStyle(segment)"
      :data-run-start="segment.placeholder ? undefined : segment.start"
      :data-search-match="segment.search ? 'true' : undefined"
      v-text="segment.text"
    ></span>
  </template>
</template>
