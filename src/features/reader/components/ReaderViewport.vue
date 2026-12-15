<script setup lang="ts">
import ReaderTextBody from '@/features/reader/components/ReaderTextBody.vue'
import type { RenderedBlock } from '@/features/reader/services/markdownSegments'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface TextSegment {
  text: string
  color: string | null
  search?: boolean
}

interface TextParagraph {
  start: number
  segments: TextSegment[]
}

const props = defineProps<{
  mode: ReaderMode
  hideScrollbar: boolean
  backgroundActive: boolean
  stickyChapterTitle: boolean
  readingRuler: boolean
  rulerDimStickyTitle: boolean
  rulerDimOpacity: number
  rulerTransitionEnabled: boolean
  pageWidth: number
  horizontalInset: number
  paragraphSpacing: number
  firstLineIndent: number
  chromeTopInset: number
  chapterTitle: string
  paragraphs: TextParagraph[]
  markdown: boolean
  markdownBlocks: RenderedBlock[]
  textViewerStyle: Record<string, string | number | undefined>
  textRulerMaskStyle: Record<string, string> | undefined
  readerTextStyle: Record<string, string | number | undefined>
  pdfViewerStyle: Record<string, string | number | undefined>
  highlightFill: (color: string | null) => string
  setViewer: (element: HTMLDivElement | null) => void
  setPdfViewer: (element: HTMLDivElement | null) => void
  setTextViewer: (element: HTMLDivElement | null) => void
  onTextScroll: () => void
  onTextWheel: (event: WheelEvent) => void
  onPauseAutoScroll: () => void
  onCaptureTextSelection: () => void
  onPdfScroll: () => void
  onPdfWheel: (event: WheelEvent) => void
  onCapturePdfSelection: () => void
}>()

function bindViewer(element: unknown): void {
  props.setViewer(element as HTMLDivElement | null)
}

function bindPdfViewer(element: unknown): void {
  props.setPdfViewer(element as HTMLDivElement | null)
}

function bindTextViewer(element: unknown): void {
  props.setTextViewer(element as HTMLDivElement | null)
}
</script>

<template>
  <div v-if="mode === 'epub' || mode === null" :ref="bindViewer" class="h-full w-full"></div>

    <div
      v-else-if="mode === 'pdf'"
      :ref="bindPdfViewer"
      class="h-full overflow-auto px-4"
      :class="{
        'reader-hide-scrollbar': hideScrollbar,
        'bg-pdf': !backgroundActive,
      }"
      :style="pdfViewerStyle"
      @scroll.passive="onPdfScroll"
      @wheel="onPdfWheel"
      @pointerdown="onPauseAutoScroll"
      @mouseup="onCapturePdfSelection"
      @keyup="onCapturePdfSelection"
    ></div>

    <div v-else class="flex h-full min-h-0 flex-col" :style="{ paddingTop: `${chromeTopInset}px` }">
      <div
        v-if="stickyChapterTitle"
        class="shrink-0 border-b border-line/60"
        :class="rulerDimStickyTitle ? '' : 'relative z-16 bg-canvas'"
        :style="{
          paddingLeft: `${horizontalInset}px`,
          paddingRight: `${horizontalInset}px`,
          opacity: readingRuler && rulerDimStickyTitle ? rulerDimOpacity : 1,
          transition: rulerTransitionEnabled ? 'opacity 180ms ease' : undefined,
        }"
      >
        <h2
          class="mx-auto py-2 text-lg font-medium"
          :style="{
            color: 'var(--ripple-reader-heading)',
            maxWidth: `${pageWidth}px`,
          }"
        >
          {{ chapterTitle }}
        </h2>
      </div>

      <div
        :ref="bindTextViewer"
        data-text-viewer
        class="min-h-0 flex-1 overflow-y-auto"
        :class="{ 'reader-hide-scrollbar': hideScrollbar }"
        :style="[textViewerStyle, textRulerMaskStyle]"
        @scroll.passive="onTextScroll"
        @wheel="onTextWheel"
        @pointerdown="onPauseAutoScroll"
        @mouseup="onCaptureTextSelection"
        @keyup="onCaptureTextSelection"
      >
        <ReaderTextBody
          :chapter-title="chapterTitle"
          :show-chapter-title="!stickyChapterTitle"
          :page-width="pageWidth"
          :paragraphs="paragraphs"
          :text-style="readerTextStyle"
          :paragraph-spacing="paragraphSpacing"
          :first-line-indent="firstLineIndent"
          :highlight-fill="highlightFill"
          :markdown="markdown"
          :blocks="markdownBlocks"
        />
      </div>
    </div>
</template>
