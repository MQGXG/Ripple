<script setup lang="ts">
interface TextSegment {
  text: string
  color: string | null
  search?: boolean
}

interface TextParagraph {
  start: number
  segments: TextSegment[]
}

defineProps<{
  chapterTitle: string
  showChapterTitle: boolean
  pageWidth: number
  paragraphs: TextParagraph[]
  textStyle: Record<string, string | number | undefined>
  paragraphSpacing: number
  firstLineIndent: number
  highlightFill: (color: string | null) => string
}>()
</script>

<template>
  <article class="mx-auto" :style="{ maxWidth: `${pageWidth}px` }">
    <h2
      v-if="showChapterTitle"
      class="mb-4 text-lg font-medium"
      :style="{ color: 'var(--ripple-reader-heading)' }"
    >
      {{ chapterTitle }}
    </h2>
    <div :style="textStyle">
      <p
        v-for="paragraph in paragraphs"
        :key="paragraph.start"
        class="whitespace-pre-wrap break-words"
        :data-text-start="paragraph.start"
        :style="{
          marginBottom: `${paragraphSpacing}em`,
          textIndent: firstLineIndent ? `${firstLineIndent}em` : undefined,
        }"
      >
        <span
          v-for="(segment, segmentIndex) in paragraph.segments"
          :key="segmentIndex"
          :class="
            segment.search
              ? 'rounded-sm bg-accent/20'
              : segment.color
                ? 'rounded-sm'
                : undefined
          "
          :style="
            !segment.search && segment.color
              ? { backgroundColor: highlightFill(segment.color), color: 'inherit' }
              : undefined
          "
          :data-search-match="segment.search ? 'true' : undefined"
          v-text="segment.text"
        ></span>
      </p>
    </div>
  </article>
</template>
