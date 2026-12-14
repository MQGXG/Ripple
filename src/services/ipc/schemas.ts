import { z } from 'zod'

export const AppInfoSchema = z.object({
  name: z.string(),
  version: z.string(),
})

export const StorageInfoSchema = z.object({
  dataRoot: z.string(),
  systemRoot: z.string(),
  databasePath: z.string(),
  databaseSizeBytes: z.number().int().nonnegative(),
  libraryRoot: z.string(),
  booksDir: z.string(),
  booksSizeBytes: z.number().int().nonnegative(),
  attachmentsDir: z.string(),
  attachmentsSizeBytes: z.number().int().nonnegative(),
  coversDir: z.string(),
  coversSizeBytes: z.number().int().nonnegative(),
  backgroundsDir: z.string(),
  backgroundsSizeBytes: z.number().int().nonnegative(),
  fontsDir: z.string(),
  fontsSizeBytes: z.number().int().nonnegative(),
  soundsDir: z.string(),
  soundsSizeBytes: z.number().int().nonnegative(),
  exportsDir: z.string(),
  exportsSizeBytes: z.number().int().nonnegative(),
  cacheDir: z.string(),
  cacheSizeBytes: z.number().int().nonnegative(),
  backupsDir: z.string(),
  backupsSizeBytes: z.number().int().nonnegative(),
  logsDir: z.string(),
  logsSizeBytes: z.number().int().nonnegative(),
  importSessionsDir: z.string(),
  importSessionsSizeBytes: z.number().int().nonnegative(),
  bookCount: z.number().int().nonnegative(),
  libraryDiskFreeBytes: z.number().int().nonnegative().nullable(),
  systemDiskFreeBytes: z.number().int().nonnegative().nullable(),
})

export const SettingsValuesSchema = z.object({
  values: z.record(z.string(), z.string()),
})

export const AppearanceBackgroundSchema = z.object({
  relativePath: z.string().nullable(),
})

export const LibraryMigrationSchema = z.object({
  targetPath: z.string(),
  files: z.number().int().nonnegative(),
  bytes: z.number().int().nonnegative(),
  requiresRestart: z.boolean(),
  sourceRemovalScheduled: z.boolean(),
})

export const SystemMigrationSchema = z.object({
  targetPath: z.string(),
  databaseBytes: z.number().int().nonnegative(),
  backupFiles: z.number().int().nonnegative(),
  backupBytes: z.number().int().nonnegative(),
  requiresRestart: z.boolean(),
  sourceRemovalScheduled: z.boolean(),
})

export const BookSummarySchema = z.object({
  id: z.string(),
  title: z.string(),
  authors: z.array(z.string()),
  format: z.string(),
  coverPath: z.string().nullable(),
  groupId: z.string().nullable(),
  createdAt: z.string(),
  updatedAt: z.string(),
  isFavorite: z.boolean(),
  progressPercent: z.number(),
  lastReadAt: z.string().nullable(),
  fileSize: z.number().int().nonnegative(),
})

export const BookGroupSchema = z.object({
  id: z.string(),
  name: z.string(),
  sortOrder: z.number().int(),
  bookCount: z.number().int().nonnegative(),
})

export const BookGroupsSchema = z.object({
  groups: z.array(BookGroupSchema),
  ungroupedCount: z.number().int().nonnegative(),
})

export const BookSummaryListSchema = z.array(BookSummarySchema)

export const TrashBookSchema = z.object({
  id: z.string(),
  title: z.string(),
  authors: z.array(z.string()),
  format: z.string(),
  coverPath: z.string().nullable(),
  deletedAt: z.string(),
  fileSize: z.number().int().nonnegative(),
})

export const TrashBookListSchema = z.array(TrashBookSchema)

export const DocumentFolderSchema = z.object({
  id: z.string(),
  workId: z.string().nullable(),
  parentId: z.string().nullable(),
  name: z.string(),
  sortOrder: z.number().int(),
  documentCount: z.number().int().nonnegative(),
  createdAt: z.string(),
  updatedAt: z.string(),
})

export const DocumentFolderListSchema = z.array(DocumentFolderSchema)

export const DocumentFolderDeleteResultSchema = z.object({
  movedDocuments: z.number().int().nonnegative(),
})

export const DocumentSummarySchema = z.object({
  id: z.string(),
  workId: z.string().nullable(),
  folderId: z.string().nullable(),
  title: z.string(),
  wordCount: z.number().int().nonnegative(),
  revision: z.number().int().nonnegative(),
  sortOrder: z.number().int().nonnegative(),
  preview: z.string(),
  createdAt: z.string(),
  updatedAt: z.string(),
  deletedAt: z.string().nullable(),
})

export const DocumentSummaryListSchema = z.array(DocumentSummarySchema)

export const RecentDocumentSchema = z.object({
  id: z.string(),
  workId: z.string(),
  workTitle: z.string(),
  title: z.string(),
  preview: z.string(),
  wordCount: z.number().int().nonnegative(),
  updatedAt: z.string(),
})

export const RecentDocumentListSchema = z.array(RecentDocumentSchema)

export const MemoSummarySchema = z.object({
  id: z.string(),
  title: z.string(),
  preview: z.string(),
  wordCount: z.number().int().nonnegative(),
  revision: z.number().int().nonnegative(),
  createdAt: z.string(),
  updatedAt: z.string(),
  deletedAt: z.string().nullable(),
})

export const MemoListSchema = z.object({
  items: z.array(MemoSummarySchema),
  total: z.number().int().nonnegative(),
})

export const MemoDetailSchema = MemoSummarySchema.extend({
  contentJson: z.record(z.string(), z.unknown()),
  contentText: z.string(),
})

export const DocumentTreeItemSchema = z.object({
  id: z.string(),
  workId: z.string(),
  folderId: z.string().nullable(),
  title: z.string(),
  sortOrder: z.number().int().nonnegative(),
  wordCount: z.number().int().nonnegative(),
  createdAt: z.string(),
  updatedAt: z.string(),
})

export const DocumentTreeItemListSchema = z.array(DocumentTreeItemSchema)

export const OutlineDocumentSchema = z.object({
  id: z.string(),
  workId: z.string(),
  title: z.string(),
  category: z.enum(['work', 'volume', 'chapter', 'idea', 'character', 'other']),
  wordCount: z.number().int().nonnegative(),
  sortOrder: z.number().int().nonnegative(),
  createdAt: z.string(),
  updatedAt: z.string(),
})

export const OutlineDocumentListSchema = z.array(OutlineDocumentSchema)

export const WriterImportSessionSummarySchema = z.object({
  sessionId: z.string(),
  title: z.string(),
  author: z.string().nullable(),
  description: z.string().nullable(),
  format: z.enum(['plain', 'markdown']),
  totalChapters: z.number().int().nonnegative(),
  warnings: z.array(z.string()),
})

export const WriterImportPreviewChapterSchema = z.object({
  index: z.number().int().nonnegative(),
  title: z.string(),
  text: z.string(),
  volumeTitle: z.string().nullable(),
})

export const WriterImportFinishResultSchema = z.object({
  workId: z.string(),
  chapters: z.number().int().nonnegative(),
  documentIds: z.array(z.string()),
  appended: z.boolean(),
})

export const BackupSummarySchema = z.object({
  path: z.string(),
  bytes: z.number().int().nonnegative(),
  files: z.number().int().nonnegative(),
  createdAt: z.string(),
})

export const BackupInspectionSchema = z.object({
  appVersion: z.string(),
  schemaVersion: z.string(),
  createdAt: z.string(),
  files: z.number().int().nonnegative(),
  bytes: z.number().int().nonnegative(),
  formatVersion: z.number().int().nonnegative(),
})

export const RestorePreparationSchema = z.object({
  requiresRestart: z.boolean(),
  files: z.number().int().nonnegative(),
  bytes: z.number().int().nonnegative(),
  createdAt: z.string(),
})

export const SearchResultSchema = z.object({
  kind: z.enum(['book', 'chapter', 'document', 'excerpt', 'note', 'memo', 'character']),
  id: z.string(),
  title: z.string(),
  snippet: z.string(),
  matchCount: z.number().int().nonnegative().nullable().optional(),
  bookId: z.string().nullable(),
  workId: z.string().nullable(),
  documentId: z.string().nullable(),
})

export const SearchResultListSchema = z.array(SearchResultSchema)

export const DocumentSnapshotResultSchema = z.object({
  skipped: z.boolean(),
  directory: z.string().nullable(),
  txtPath: z.string().nullable(),
  jsonPath: z.string().nullable(),
})

export const DocumentVersionDetailSchema = z.object({
  id: z.string(),
  documentId: z.string(),
  versionNumber: z.number().int().positive(),
  isAuto: z.boolean(),
  changeSummary: z.string().nullable(),
  contentJson: z.record(z.string(), z.unknown()),
  contentText: z.string(),
  wordCount: z.number().int().nonnegative(),
  createdAt: z.string(),
})

export const DocumentHistoryStatsSchema = z.object({
  totalCount: z.number().int().nonnegative(),
  totalBytes: z.number().int().nonnegative(),
  autoCount: z.number().int().nonnegative(),
  manualCount: z.number().int().nonnegative(),
  documentCount: z.number().int().nonnegative(),
  documentBytes: z.number().int().nonnegative(),
  documentAutoCount: z.number().int().nonnegative(),
  documentManualCount: z.number().int().nonnegative(),
  oldestAt: z.string().nullable(),
  newestAt: z.string().nullable(),
})

export const DocumentHistoryCleanupResultSchema = z.object({
  removed: z.number().int().nonnegative(),
  freedBytes: z.number().int().nonnegative(),
})

export const DocumentWordTotalSchema = z.number().int().nonnegative()

export const WriterWorkSchema = z.object({
  id: z.string(),
  title: z.string(),
  author: z.string().nullable(),
  description: z.string().nullable(),
  coverPath: z.string().nullable(),
  groupId: z.string().nullable(),
  sortOrder: z.number().int(),
  hiddenAt: z.string().nullable(),
  volumeCount: z.number().int().nonnegative(),
  chapterCount: z.number().int().nonnegative(),
  wordCount: z.number().int().nonnegative(),
  createdAt: z.string(),
  updatedAt: z.string(),
  deletedAt: z.string().nullable(),
})

export const WriterWorkListSchema = z.array(WriterWorkSchema)

export const WriterWorkGroupSchema = z.object({
  id: z.string(),
  name: z.string(),
  sortOrder: z.number().int(),
  hiddenAt: z.string().nullable(),
  createdAt: z.string(),
  updatedAt: z.string(),
})

export const WriterWorkGroupListSchema = z.array(WriterWorkGroupSchema)

export const WriterFontSchema = z.object({
  id: z.string(),
  name: z.string(),
  relativePath: z.string(),
  format: z.string(),
  sizeBytes: z.number().int().nonnegative(),
  createdAt: z.string(),
})

export const WriterFontListSchema = z.array(WriterFontSchema)

export const WriterSoundSchema = z.object({
  id: z.string(),
  name: z.string(),
  relativePath: z.string(),
  format: z.string(),
  sizeBytes: z.number().int().nonnegative(),
  createdAt: z.string(),
})

export const WriterSoundListSchema = z.array(WriterSoundSchema)

export const DocumentDetailSchema = DocumentSummarySchema.extend({
  contentJson: z.record(z.string(), z.unknown()),
  contentText: z.string(),
})

export const DocumentVersionSummarySchema = z.object({
  id: z.string(),
  documentId: z.string(),
  versionNumber: z.number().int().positive(),
  isAuto: z.boolean(),
  changeSummary: z.string().nullable(),
  preview: z.string(),
  createdAt: z.string(),
})

export const DocumentVersionSummaryListSchema = z.array(DocumentVersionSummarySchema)

export const DocumentAssetSchema = z.object({
  id: z.string(),
  documentId: z.string(),
  relativePath: z.string(),
  mimeType: z.string().nullable(),
  createdAt: z.string(),
})

export const MarkdownFileSchema = z.object({
  filename: z.string(),
  text: z.string(),
})

export const MarkdownExportResultSchema = z.object({
  path: z.string(),
  bytes: z.number().int().nonnegative(),
})

export const DocxExportResultSchema = z.object({
  path: z.string(),
  bytes: z.number().int().nonnegative(),
  chapters: z.number().int().nonnegative(),
  warnings: z.array(z.string()),
})

export const MemoFileImportSchema = z.object({
  title: z.string(),
  markdown: z.string(),
  warnings: z.array(z.string()),
})

export const MemoDocxExportSchema = z.object({
  path: z.string(),
  bytes: z.number().int().nonnegative(),
  warnings: z.array(z.string()),
})

export const MemoEpubExportSchema = z.object({
  path: z.string(),
  bytes: z.number().int().nonnegative(),
  warnings: z.array(z.string()),
})

export const EpubExportResultSchema = z.object({
  path: z.string(),
  bytes: z.number().int().nonnegative(),
  chapters: z.number().int().nonnegative(),
  warnings: z.array(z.string()),
})

export const MarkdownFolderExportResultSchema = z.object({
  directory: z.string(),
  files: z.number().int().nonnegative(),
  bytes: z.number().int().nonnegative(),
})

export const BookDetailSchema = z.object({
  id: z.string(),
  title: z.string(),
  subtitle: z.string().nullable(),
  authors: z.array(z.string()),
  publisher: z.string().nullable(),
  publishedAt: z.string().nullable(),
  language: z.string().nullable(),
  description: z.string().nullable(),
  coverPath: z.string().nullable(),
  format: z.string(),
  isFavorite: z.boolean(),
  createdAt: z.string(),
  updatedAt: z.string(),
})

export const BookImportResultSchema = z.object({
  taskId: z.string(),
  book: BookDetailSchema,
})

export const BookChapterSchema = z.object({
  id: z.string(),
  bookId: z.string(),
  parentId: z.string().nullable(),
  title: z.string(),
  href: z.string().nullable(),
  orderIndex: z.number().int().nonnegative(),
})

export const BookChapterListSchema = z.array(BookChapterSchema)

export const BookFileSchema = z.object({
  id: z.string(),
  bookId: z.string(),
  relativePath: z.string(),
  originalFilename: z.string(),
  fileFormat: z.string(),
  mimeType: z.string().nullable(),
  fileSize: z.number().int().nonnegative(),
  fileHash: z.string(),
  importedAt: z.string(),
})

export const BookFileListSchema = z.array(BookFileSchema)

export const BookFileExportSchema = z.object({
  path: z.string(),
  bytes: z.number().int().nonnegative(),
})

export const ReadingProgressSchema = z.object({
  bookId: z.string(),
  locatorJson: z.string(),
  progressPercent: z.number().min(0).max(1),
  lastReadAt: z.string(),
  updatedAt: z.string(),
})

export const BookmarkSchema = z.object({
  id: z.string(),
  bookId: z.string(),
  locatorJson: z.string(),
  label: z.string().nullable(),
  createdAt: z.string(),
})

export const BookmarkListSchema = z.array(BookmarkSchema)

export const RecentBookSchema = z.object({
  bookId: z.string(),
  title: z.string(),
  format: z.string(),
  progressPercent: z.number().min(0).max(1),
  lastReadAt: z.string(),
})

export const RecentBookListSchema = z.array(RecentBookSchema)

export const ReaderNoteSchema = z.object({
  id: z.string(),
  bookId: z.string(),
  locatorJson: z.string(),
  quote: z.string(),
  content: z.string(),
  createdAt: z.string(),
  updatedAt: z.string(),
})

export const ReaderNoteListSchema = z.array(ReaderNoteSchema)

export const ReaderWindowOpenedSchema = z.object({
  label: z.string(),
  created: z.boolean(),
})

export const ReaderBackgroundSlotSchema = z.object({
  relativePath: z.string().nullable(),
  opacity: z.number().min(0).max(1),
  fill: z.enum(['cover', 'contain', 'tile']),
  blur: z.number().min(0).max(24),
})

export const ReaderBackgroundSchema = z.object({
  enabled: z.boolean(),
  light: ReaderBackgroundSlotSchema,
  dark: ReaderBackgroundSlotSchema,
})

export const ReaderBackgroundStateSchema = z.object({
  global: ReaderBackgroundSchema,
  book: ReaderBackgroundSchema.nullable(),
})

export const WriterBackgroundSlotSchema = z.object({
  relativePath: z.string().nullable(),
  opacity: z.number().min(0).max(1),
  fill: z.enum(['cover', 'contain', 'tile']),
  blur: z.number().min(0).max(24),
})

export const WriterBackgroundSchema = z.object({
  enabled: z.boolean(),
  light: WriterBackgroundSlotSchema,
  dark: WriterBackgroundSlotSchema,
})

export const DailyReadingSchema = z.object({
  date: z.string(),
  seconds: z.number().int().nonnegative(),
})

export const BookReadingStatSchema = z.object({
  bookId: z.string(),
  title: z.string(),
  seconds: z.number().int().nonnegative(),
  sessions: z.number().int().nonnegative(),
  characters: z.number().int().nonnegative(),
  pages: z.number().int().nonnegative(),
  progressPercent: z.number().min(0).max(1),
  lastReadAt: z.string().nullable(),
})

export const ContentCountsSchema = z.object({
  books: z.number().int().nonnegative(),
  booksStarted: z.number().int().nonnegative(),
  booksFinished: z.number().int().nonnegative(),
  excerpts: z.number().int().nonnegative(),
  notes: z.number().int().nonnegative(),
  tags: z.number().int().nonnegative(),
  highlights: z.number().int().nonnegative(),
  bookmarks: z.number().int().nonnegative(),
})

export const RecentReadingSchema = z.object({
  bookId: z.string(),
  title: z.string(),
  progressPercent: z.number().min(0).max(1),
  lastReadAt: z.string(),
})

export const ReadingGoalSchema = z.object({
  period: z.string(),
  targetSeconds: z.number().int().nonnegative(),
})

export const HourlyReadingSchema = z.object({
  hour: z.number().int().min(0).max(23),
  seconds: z.number().int().nonnegative(),
})

export const FormatReadingStatSchema = z.object({
  format: z.string(),
  seconds: z.number().int().nonnegative(),
  characters: z.number().int().nonnegative(),
  pages: z.number().int().nonnegative(),
  sessions: z.number().int().nonnegative(),
  readingSpeed: z.number().nonnegative(),
})

export const ReadingStatsSchema = z.object({
  totalSeconds: z.number().int().nonnegative(),
  todaySeconds: z.number().int().nonnegative(),
  weekSeconds: z.number().int().nonnegative(),
  monthSeconds: z.number().int().nonnegative(),
  activeDays: z.number().int().nonnegative(),
  streakDays: z.number().int().nonnegative(),
  longestStreakDays: z.number().int().nonnegative(),
  averagePerActiveDaySeconds: z.number().int().nonnegative(),
  bestDay: DailyReadingSchema.nullable(),
  totalCharacters: z.number().int().nonnegative(),
  totalPages: z.number().int().nonnegative(),
  readingSpeed: z.number().nonnegative(),
  todayCharacters: z.number().int().nonnegative(),
  todayReadingSpeed: z.number().nonnegative(),
  totalSessions: z.number().int().nonnegative(),
  goals: z.array(ReadingGoalSchema),
  hourly: z.array(HourlyReadingSchema),
  formatStats: z.array(FormatReadingStatSchema),
  counts: ContentCountsSchema,
  daily: z.array(DailyReadingSchema),
  bookStats: z.array(BookReadingStatSchema),
  recentBooks: z.array(RecentReadingSchema),
})

export const DailyWritingSchema = z.object({
  date: z.string(),
  characters: z.number().int().nonnegative(),
  seconds: z.number().int().nonnegative(),
})

export const HourlyWritingSchema = z.object({
  hour: z.number().int().min(0).max(23),
  characters: z.number().int().nonnegative(),
  seconds: z.number().int().nonnegative(),
})

export const WorkWritingStatSchema = z.object({
  workId: z.string(),
  title: z.string(),
  wordCount: z.number().int().nonnegative(),
  characters: z.number().int().nonnegative(),
  seconds: z.number().int().nonnegative(),
  sessions: z.number().int().nonnegative(),
  lastWrittenAt: z.string().nullable(),
})

export const WritingStatsSchema = z.object({
  totalSeconds: z.number().int().nonnegative(),
  todaySeconds: z.number().int().nonnegative(),
  weekSeconds: z.number().int().nonnegative(),
  monthSeconds: z.number().int().nonnegative(),
  totalCharacters: z.number().int().nonnegative(),
  todayCharacters: z.number().int().nonnegative(),
  weekCharacters: z.number().int().nonnegative(),
  monthCharacters: z.number().int().nonnegative(),
  activeDays: z.number().int().nonnegative(),
  streakDays: z.number().int().nonnegative(),
  longestStreakDays: z.number().int().nonnegative(),
  averagePerActiveDayCharacters: z.number().int().nonnegative(),
  bestDay: DailyWritingSchema.nullable(),
  writingSpeed: z.number().nonnegative(),
  todayWritingSpeed: z.number().nonnegative(),
  totalSessions: z.number().int().nonnegative(),
  currentWords: z.number().int().nonnegative(),
  hourly: z.array(HourlyWritingSchema),
  daily: z.array(DailyWritingSchema),
  workStats: z.array(WorkWritingStatSchema),
})

export const HighlightAnnotationSchema = z.object({
  id: z.string(),
  highlightId: z.string(),
  bookId: z.string(),
  content: z.string(),
  createdAt: z.string(),
  updatedAt: z.string(),
})

export const HighlightSchema = z.object({
  id: z.string(),
  bookId: z.string(),
  locatorJson: z.string(),
  selectedText: z.string(),
  color: z.string().nullable(),
  createdAt: z.string(),
  updatedAt: z.string(),
  annotations: z.array(HighlightAnnotationSchema),
})

export const HighlightListSchema = z.array(HighlightSchema)

export const TagSchema = z.object({
  id: z.string(),
  name: z.string(),
  createdAt: z.string(),
})

export const TagUsageSchema = TagSchema.extend({
  count: z.number().int().nonnegative(),
})

export const TagUsageListSchema = z.array(TagUsageSchema)

export const CharacterGroupSchema = z.object({
  id: z.string(),
  workId: z.string(),
  name: z.string(),
  sortOrder: z.number().int().nonnegative(),
  createdAt: z.string(),
  updatedAt: z.string(),
})

export const CharacterGroupListSchema = z.array(CharacterGroupSchema)

export const CharacterAliasSchema = z.object({
  name: z.string(),
  recognize: z.boolean(),
})

export const CharacterAttributeSchema = z.object({
  key: z.string(),
  value: z.string(),
})

export const CharacterSummarySchema = z.object({
  id: z.string(),
  workId: z.string(),
  groupId: z.string().nullable(),
  name: z.string(),
  tagline: z.string(),
  aliases: z.array(CharacterAliasSchema),
  introPreview: z.string(),
  profileDocumentId: z.string().nullable(),
  color: z.string(),
  sortOrder: z.number().int().nonnegative(),
  revision: z.number().int().nonnegative(),
  createdAt: z.string(),
  updatedAt: z.string(),
  deletedAt: z.string().nullable(),
  tags: z.array(TagSchema),
})

export const CharacterSummaryListSchema = z.array(CharacterSummarySchema)

export const CharacterDetailSchema = CharacterSummarySchema.extend({
  introJson: z.record(z.string(), z.unknown()),
  introText: z.string(),
  attributes: z.array(CharacterAttributeSchema),
})

export const ForeshadowLocatorSchema = z.object({
  documentId: z.string(),
  documentTitle: z.string(),
  from: z.number().int().nonnegative(),
  to: z.number().int().nonnegative(),
  text: z.string(),
})

export const ForeshadowSchema = z.object({
  id: z.string(),
  workId: z.string(),
  title: z.string(),
  description: z.string(),
  status: z.enum(['unplanted', 'planted', 'recovered']),
  plantedLocator: ForeshadowLocatorSchema.nullable(),
  recoveredLocator: ForeshadowLocatorSchema.nullable(),
  sortOrder: z.number().int().nonnegative(),
  revision: z.number().int().nonnegative(),
  createdAt: z.string(),
  updatedAt: z.string(),
  deletedAt: z.string().nullable(),
})

export const ForeshadowListSchema = z.array(ForeshadowSchema)

export const CharacterAppearanceOverviewSchema = z.object({
  characterId: z.string(),
  documentCount: z.number().int().nonnegative(),
  totalCount: z.number().int().nonnegative(),
})

export const CharacterAppearanceOverviewListSchema = z.array(CharacterAppearanceOverviewSchema)

export const CharacterAppearanceSchema = z.object({
  documentId: z.string(),
  documentTitle: z.string(),
  occurrenceCount: z.number().int().nonnegative(),
  firstOffset: z.number().int().nullable(),
})

export const CharacterAppearanceListSchema = z.array(CharacterAppearanceSchema)

export const CharacterRelationSchema = z.object({
  id: z.string(),
  workId: z.string(),
  fromCharacterId: z.string(),
  toCharacterId: z.string(),
  fromName: z.string(),
  toName: z.string(),
  fromLabel: z.string(),
  toLabel: z.string(),
  description: z.string(),
  sortOrder: z.number().int().nonnegative(),
  createdAt: z.string(),
  updatedAt: z.string(),
})

export const CharacterRelationListSchema = z.array(CharacterRelationSchema)

export const CitedNoteSchema = z.object({
  id: z.string(),
  title: z.string().nullable(),
})

export const ExcerptSchema = z.object({
  id: z.string(),
  bookId: z.string().nullable(),
  documentId: z.string().nullable(),
  chapterId: z.string().nullable(),
  locatorJson: z.string().nullable(),
  content: z.string(),
  note: z.string().nullable(),
  bookTitle: z.string().nullable(),
  bookFormat: z.string().nullable(),
  createdAt: z.string(),
  updatedAt: z.string(),
  tags: z.array(TagSchema),
  citedBy: z.array(CitedNoteSchema),
})

export const ExcerptListSchema = z.array(ExcerptSchema)

export const ExcerptExportResultSchema = z.object({
  count: z.number().int().nonnegative(),
  path: z.string(),
})

export const TermHighlightSchema = z.object({
  id: z.string(),
  bookId: z.string().nullable(),
  color: z.string(),
  terms: z.array(z.string()),
  createdAt: z.string(),
  updatedAt: z.string(),
})

export const TermHighlightListSchema = z.array(TermHighlightSchema)

export const ContentColorSettingsSchema = z.object({
  enabled: z.boolean(),
  quote: z.boolean(),
  bracket: z.boolean(),
  punctuation: z.boolean(),
  number: z.boolean(),
  english: z.boolean(),
  marker: z.boolean(),
  quoteColor: z.string(),
  bracketColor: z.string(),
  punctuationColor: z.string(),
  numberColor: z.string(),
  englishColor: z.string(),
  markerColor: z.string(),
})

export const TermHighlightExportResultSchema = z.object({
  count: z.number().int().nonnegative(),
  path: z.string(),
})

export const TermHighlightImportResultSchema = z.object({
  imported: z.number().int().nonnegative(),
})

export const CitedExcerptSchema = z.object({
  id: z.string(),
  bookId: z.string().nullable(),
  locatorJson: z.string().nullable(),
  content: z.string(),
  bookTitle: z.string().nullable(),
  bookFormat: z.string().nullable(),
})

export const NoteSchema = z.object({
  id: z.string(),
  title: z.string().nullable(),
  content: z.string(),
  createdAt: z.string(),
  updatedAt: z.string(),
  tags: z.array(TagSchema),
  citations: z.array(CitedExcerptSchema),
})

export const NoteListSchema = z.array(NoteSchema)

export const TaskStatusSchema = z.enum(['pending', 'running', 'completed', 'failed', 'cancelled'])

export const TaskSnapshotSchema = z.object({
  id: z.string(),
  kind: z.string(),
  status: TaskStatusSchema,
  processed: z.number().int().nonnegative(),
  total: z.number().int().nonnegative().nullable(),
  message: z.string().nullable(),
})

export const TaskSnapshotListSchema = z.array(TaskSnapshotSchema)
