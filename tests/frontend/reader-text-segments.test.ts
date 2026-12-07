import { describe, expect, it } from 'vitest'
import { ref } from 'vue'
import { useReaderTextSegments } from '@/features/reader/composables/useReaderTextSegments'

function setup(overrides: Record<string, unknown> = {}) {
  return useReaderTextSegments({
    currentTextChapter: ref('abcdef'),
    currentTextHighlights: ref([{ start: 1, end: 3, color: 'yellow' }]),
    textSearchRange: ref(null),
    ...overrides,
  })
}

describe('useReaderTextSegments', () => {
  it('splits text by highlight boundaries', () => {
    const { textParagraphs } = setup()

    expect(textParagraphs.value).toHaveLength(1)
    expect(textParagraphs.value[0]!.segments).toEqual([
      { text: 'a', color: null, search: false },
      { text: 'bc', color: 'yellow', search: false },
      { text: 'def', color: null, search: false },
    ])
  })

  it('marks search hits and ignores highlight color inside them', () => {
    const { textParagraphs } = setup({
      textSearchRange: ref({ start: 2, end: 4 }),
    })

    expect(textParagraphs.value[0]!.segments).toEqual([
      { text: 'a', color: null, search: false },
      { text: 'b', color: 'yellow', search: false },
      { text: 'c', color: null, search: true },
      { text: 'd', color: null, search: true },
      { text: 'ef', color: null, search: false },
    ])
  })
})
