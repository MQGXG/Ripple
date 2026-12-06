import type { Excerpt, ReaderNote } from '@/types/app'

export type ReaderSidebarTab =
  | 'toc'
  | 'bookmarks'
  | 'highlights'
  | 'excerpts'
  | 'notes'
  | 'terms'

export interface ReaderExcerptItem {
  excerpt: Excerpt
  label: string
}

export interface ReaderNoteGroup {
  key: string
  label: string
  notes: ReaderNote[]
}
