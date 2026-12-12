import type { ReaderCommand } from '@/features/reader/services/readerCommands'

export interface ReaderMoreMenuItem {
  id: string
  label: string
  shortcut?: string
  active?: boolean
  disabled?: boolean
  command: ReaderCommand
}

export interface ReaderMoreMenuSection {
  label: string
  items: ReaderMoreMenuItem[]
}
