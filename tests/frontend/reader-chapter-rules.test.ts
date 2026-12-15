import { describe, expect, it, vi } from 'vitest'
import { nextTick, ref } from 'vue'
import { useReaderChapterRules } from '@/features/reader/composables/useReaderChapterRules'
import type { TextChapter } from '@/features/reader/services/textReader'

describe('useReaderChapterRules', () => {
  it('splits text, clamps the chapter index and resets the scroll position', async () => {
    const textChapters = ref<TextChapter[]>([])
    const textChapterIndex = ref(5)
    const scrollText = vi.fn()
    const onApplied = vi.fn()

    const rules = useReaderChapterRules({
      textSource: ref('第一段\n第二段'),
      textFormat: ref<'txt' | 'md'>('txt'),
      textChapters,
      textChapterIndex,
      scrollText,
      onApplied,
    })

    rules.applyTextChapters()
    await nextTick()

    expect(textChapters.value.length).toBeGreaterThan(0)
    expect(textChapterIndex.value).toBe(0)
    expect(scrollText).toHaveBeenCalledOnce()
    expect(onApplied).toHaveBeenCalledOnce()
  })

  it('does nothing when there is no text source', async () => {
    const scrollText = vi.fn()
    const onApplied = vi.fn()

    const rules = useReaderChapterRules({
      textSource: ref(''),
      textFormat: ref<'txt' | 'md'>('txt'),
      textChapters: ref<TextChapter[]>([]),
      textChapterIndex: ref(0),
      scrollText,
      onApplied,
    })

    rules.applyTextChapters()
    await nextTick()

    expect(scrollText).not.toHaveBeenCalled()
    expect(onApplied).not.toHaveBeenCalled()
  })

  it('exposes a chapter rules panel state', () => {
    const rules = useReaderChapterRules({
      textSource: ref(''),
      textFormat: ref<'txt' | 'md'>('txt'),
      textChapters: ref<TextChapter[]>([]),
      textChapterIndex: ref(0),
      scrollText: () => {},
      onApplied: () => {},
    })

    expect(rules.chapterRulesOpen.value).toBe(false)
    rules.chapterRulesOpen.value = true
    expect(rules.chapterRulesOpen.value).toBe(true)
  })
})
