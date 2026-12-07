import { computed } from 'vue'
import type { ReaderExcerptItem } from '../components/readerSidebarTypes'
import type { ReaderLocator, ReaderTocItem } from '../services/readerAdapter'
import type { TextChapter } from '../services/textReader'
import { parseReaderLocator } from '../services/readerUtils'
import type { Excerpt, Highlight, ReaderNote } from '@/types/app'

interface ReaderListsOptions {
  textChapters: { readonly value: TextChapter[] }
  toc: { readonly value: ReaderTocItem[] }
  highlights: { readonly value: Highlight[] }
  excerpts: { readonly value: Excerpt[] }
  readerNotes: { readonly value: ReaderNote[] }
}

/**
 * 侧栏与标注列表的纯派生计算：位置标签、摘录项、笔记分组、高亮分组。
 */
export function useReaderLists(options: ReaderListsOptions) {
  const { textChapters, toc, highlights, excerpts, readerNotes } = options

  function locatorLabel(locator: ReaderLocator | null): string {
    if (!locator) return '未知位置'

    if (locator.type === 'text') {
      return textChapters.value[locator.chapter]?.title ?? `第 ${locator.chapter + 1} 章`
    }

    if (locator.type === 'pdf') {
      return `第 ${locator.page} 页`
    }

    const target = locator.href?.split('#')[0]

    if (!target) return 'EPUB'

    return (
      toc.value.find((item) => item.href === locator.href || item.href.split('#')[0] === target)
        ?.label ??
      target.split('/').pop() ??
      'EPUB'
    )
  }

  const highlightGroups = computed(() => {
    const groups = new Map<string, { key: string; label: string; items: Highlight[] }>()

    for (const highlight of highlights.value) {
      const locator = parseReaderLocator(highlight.locatorJson)
      let key = 'ungrouped'
      let label = '本书标注'

      if (locator?.type === 'epub' && locator.href) {
        const target = locator.href.split('#')[0]
        const item = toc.value.find(
          (entry) => entry.href === locator.href || entry.href.split('#')[0] === target,
        )
        key = item?.id ?? target
        label = item?.label ?? target
      } else if (locator?.type === 'text') {
        key = `text-${locator.chapter}`
        label = textChapters.value[locator.chapter]?.title ?? `第 ${locator.chapter + 1} 章`
      } else if (locator?.type === 'pdf') {
        key = `pdf-${locator.page}`
        label = `第 ${locator.page} 页`
      }

      const group = groups.get(key) ?? { key, label, items: [] }
      group.items.push(highlight)
      groups.set(key, group)
    }

    return [...groups.values()]
  })

  const excerptItems = computed<ReaderExcerptItem[]>(() =>
    excerpts.value.map((excerpt) => ({
      excerpt,
      label: locatorLabel(excerpt.locatorJson ? parseReaderLocator(excerpt.locatorJson) : null),
    })),
  )

  const readerNoteGroups = computed(() => {
    const groups = new Map<string, { key: string; label: string; notes: ReaderNote[] }>()

    for (const note of readerNotes.value) {
      const label = locatorLabel(parseReaderLocator(note.locatorJson))
      const key = label
      const group = groups.get(key) ?? { key, label, notes: [] }
      group.notes.push(note)
      groups.set(key, group)
    }

    return [...groups.values()]
  })

  return { locatorLabel, highlightGroups, excerptItems, readerNoteGroups }
}
