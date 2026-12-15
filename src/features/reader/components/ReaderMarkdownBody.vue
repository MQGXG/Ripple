<script setup lang="ts">
import ReaderMarkdownInline from './ReaderMarkdownInline.vue'
import type { RenderedBlock } from '../services/markdownSegments'

defineOptions({ name: 'ReaderMarkdownBody' })

defineProps<{
  blocks: RenderedBlock[]
  highlightFill: (color: string | null) => string
  paragraphSpacing: number
}>()

const headingClasses: Record<number, string> = {
  1: 'mt-7 mb-3 text-2xl font-semibold',
  2: 'mt-6 mb-3 text-xl font-semibold',
  3: 'mt-5 mb-2 text-lg font-semibold',
  4: 'mt-4 mb-2 text-base font-semibold',
  5: 'mt-4 mb-2 text-sm font-semibold',
  6: 'mt-4 mb-2 text-sm font-semibold',
}

function headingTag(level: number): string {
  return `h${Math.min(6, Math.max(1, level))}`
}
</script>

<template>
  <template v-for="block in blocks" :key="`${block.type}-${block.start}`">
    <component
      :is="headingTag(block.level)"
      v-if="block.type === 'heading'"
      :data-text-start="block.start"
      :class="headingClasses[block.level] ?? headingClasses[4]"
      :style="{ color: 'var(--ripple-reader-heading)' }"
    >
      <ReaderMarkdownInline :segments="block.segments" :highlight-fill="highlightFill" />
    </component>

    <p
      v-else-if="block.type === 'paragraph'"
      :data-text-start="block.start"
      class="break-words"
      :style="{ marginBottom: `${paragraphSpacing}em` }"
    >
      <ReaderMarkdownInline :segments="block.segments" :highlight-fill="highlightFill" />
    </p>

    <pre
      v-else-if="block.type === 'code'"
      :data-text-start="block.start"
      class="my-4 overflow-x-auto rounded-md border border-line bg-surface p-3 text-sm leading-relaxed"
    ><code class="whitespace-pre font-mono"><ReaderMarkdownInline
          :segments="block.segments"
          :highlight-fill="highlightFill"
        /></code></pre>

    <ul
      v-else-if="block.type === 'list' && !block.ordered"
      :data-text-start="block.start"
      class="my-3 list-disc space-y-1 pl-5"
    >
      <li v-for="(item, itemIndex) in block.items" :key="itemIndex" :data-text-start="item.start">
        <span v-if="item.task" class="mr-1.5 select-none">{{ item.checked ? '☑' : '☐' }}</span>
        <ReaderMarkdownInline :segments="item.segments" :highlight-fill="highlightFill" />
        <ReaderMarkdownBody
          v-if="item.children.length > 0"
          :blocks="item.children"
          :highlight-fill="highlightFill"
          :paragraph-spacing="paragraphSpacing"
          class="mt-1"
        />
      </li>
    </ul>

    <ol
      v-else-if="block.type === 'list'"
      :data-text-start="block.start"
      :start="block.startNumber"
      class="my-3 list-decimal space-y-1 pl-5"
    >
      <li v-for="(item, itemIndex) in block.items" :key="itemIndex" :data-text-start="item.start">
        <span v-if="item.task" class="mr-1.5 select-none">{{ item.checked ? '☑' : '☐' }}</span>
        <ReaderMarkdownInline :segments="item.segments" :highlight-fill="highlightFill" />
        <ReaderMarkdownBody
          v-if="item.children.length > 0"
          :blocks="item.children"
          :highlight-fill="highlightFill"
          :paragraph-spacing="paragraphSpacing"
          class="mt-1"
        />
      </li>
    </ol>

    <blockquote
      v-else-if="block.type === 'quote'"
      :data-text-start="block.start"
      class="my-4 border-l-2 border-line pl-4 text-ink/75"
    >
      <ReaderMarkdownBody
        :blocks="block.blocks"
        :highlight-fill="highlightFill"
        :paragraph-spacing="paragraphSpacing"
      />
    </blockquote>

    <!--
      表格固定布局：单元格等宽并按容器宽度自动换行。
      `overflow-wrap: anywhere` 让长路径、URL、无空格标识符也能断行，
      避免整张表被最长单元格撑开、正文只能横向拖动。
    -->
    <div v-else-if="block.type === 'table'" class="my-4 overflow-x-auto">
      <table :data-text-start="block.start" class="w-full table-fixed border-collapse text-sm">
        <thead v-if="block.header">
          <tr>
            <th
              v-for="(cell, cellIndex) in block.header.cells"
              :key="cellIndex"
              class="border border-line bg-surface px-2 py-1 text-left align-top font-semibold break-words [overflow-wrap:anywhere]"
            >
              <ReaderMarkdownInline :segments="cell" :highlight-fill="highlightFill" />
            </th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="(row, rowIndex) in block.rows" :key="rowIndex">
            <td
              v-for="(cell, cellIndex) in row.cells"
              :key="cellIndex"
              class="border border-line px-2 py-1 align-top break-words [overflow-wrap:anywhere]"
            >
              <ReaderMarkdownInline :segments="cell" :highlight-fill="highlightFill" />
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <hr v-else-if="block.type === 'hr'" class="my-6 border-line" />
  </template>
</template>
