import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { describe, expect, it } from 'vitest'
import type { ZodType } from 'zod'
import {
  AppInfoSchema,
  AppearanceBackgroundSchema,
  BookChapterListSchema,
  BookDetailSchema,
  BookFileListSchema,
  BookGroupsSchema,
  BookmarkListSchema,
  BookSummaryListSchema,
  ContentColorSettingsSchema,
  DocumentAssetSchema,
  DocumentDetailSchema,
  DocumentFolderDeleteResultSchema,
  DocumentFolderListSchema,
  DocumentSummaryListSchema,
  DocumentVersionSummaryListSchema,
  ExcerptListSchema,
  HighlightListSchema,
  MarkdownExportResultSchema,
  MarkdownFileSchema,
  LibraryMigrationSchema,
  MemoDetailSchema,
  MemoListSchema,
  NoteListSchema,
  ReaderNoteListSchema,
  SettingsValuesSchema,
  StorageInfoSchema,
  SystemMigrationSchema,
  TagUsageListSchema,
  TermHighlightListSchema,
  WriterBackgroundSchema,
  WriterWorkGroupListSchema,
  WriterWorkListSchema,
} from '@/services/ipc/schemas'

const FIXTURE_DIR = resolve(process.cwd(), 'tests/fixtures/ipc')

const CONTRACTS: Array<{ file: string; schema: ZodType }> = [
  { file: 'app_info.json', schema: AppInfoSchema },
  { file: 'storage_info.json', schema: StorageInfoSchema },
  { file: 'book_summary_list.json', schema: BookSummaryListSchema },
  { file: 'book_detail.json', schema: BookDetailSchema },
  { file: 'book_chapter_list.json', schema: BookChapterListSchema },
  { file: 'book_file_list.json', schema: BookFileListSchema },
  { file: 'book_groups.json', schema: BookGroupsSchema },
  { file: 'document_folder_list.json', schema: DocumentFolderListSchema },
  { file: 'document_folder_delete.json', schema: DocumentFolderDeleteResultSchema },
  { file: 'document_summary_list.json', schema: DocumentSummaryListSchema },
  { file: 'document_detail.json', schema: DocumentDetailSchema },
  { file: 'document_version_list.json', schema: DocumentVersionSummaryListSchema },
  { file: 'document_asset.json', schema: DocumentAssetSchema },
  { file: 'memo_summary_list.json', schema: MemoListSchema },
  { file: 'memo_detail.json', schema: MemoDetailSchema },
  { file: 'writer_work_list.json', schema: WriterWorkListSchema },
  { file: 'writer_work_group_list.json', schema: WriterWorkGroupListSchema },
  { file: 'markdown_file.json', schema: MarkdownFileSchema },
  { file: 'markdown_export_result.json', schema: MarkdownExportResultSchema },
  { file: 'bookmark_list.json', schema: BookmarkListSchema },
  { file: 'highlight_list.json', schema: HighlightListSchema },
  { file: 'excerpt_list.json', schema: ExcerptListSchema },
  { file: 'note_list.json', schema: NoteListSchema },
  { file: 'tag_usage_list.json', schema: TagUsageListSchema },
  { file: 'reader_note_list.json', schema: ReaderNoteListSchema },
  { file: 'term_highlight_list.json', schema: TermHighlightListSchema },
  { file: 'content_color_settings.json', schema: ContentColorSettingsSchema },
  { file: 'settings_values.json', schema: SettingsValuesSchema },
  { file: 'appearance_background.json', schema: AppearanceBackgroundSchema },
  { file: 'writer_background.json', schema: WriterBackgroundSchema },
  { file: 'library_migration.json', schema: LibraryMigrationSchema },
  { file: 'system_migration.json', schema: SystemMigrationSchema },
]

describe('IPC response fixtures', () => {
  for (const { file, schema } of CONTRACTS) {
    it(`validates ${file}`, () => {
      const raw = readFileSync(resolve(FIXTURE_DIR, file), 'utf8')

      expect(() => schema.parse(JSON.parse(raw))).not.toThrow()
    })
  }
})
