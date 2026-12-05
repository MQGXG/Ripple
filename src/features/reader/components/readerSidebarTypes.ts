import type { Excerpt } from '@/types/app'

export type ReaderSidebarTab = 'toc' | 'bookmarks' | 'highlights' | 'excerpts'

export interface ReaderExcerptItem {
  excerpt: Excerpt
  label: string
}
