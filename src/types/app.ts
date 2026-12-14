export interface AppInfo {
  name: string
  version: string
}

export interface StorageInfo {
  dataRoot: string
  systemRoot: string
  databasePath: string
  databaseSizeBytes: number
  libraryRoot: string
  booksDir: string
  booksSizeBytes: number
  attachmentsDir: string
  attachmentsSizeBytes: number
  coversDir: string
  coversSizeBytes: number
  backgroundsDir: string
  backgroundsSizeBytes: number
  fontsDir: string
  fontsSizeBytes: number
  soundsDir: string
  soundsSizeBytes: number
  exportsDir: string
  exportsSizeBytes: number
  cacheDir: string
  cacheSizeBytes: number
  backupsDir: string
  backupsSizeBytes: number
  logsDir: string
  logsSizeBytes: number
  importSessionsDir: string
  importSessionsSizeBytes: number
  bookCount: number
  libraryDiskFreeBytes: number | null
  systemDiskFreeBytes: number | null
}

export interface BookSummary {
  id: string
  title: string
  authors: string[]
  format: string
  coverPath: string | null
  groupId: string | null
  createdAt: string
  updatedAt: string
  isFavorite: boolean
  progressPercent: number
  lastReadAt: string | null
  fileSize: number
}

/** 回收站中的书籍。 */
export interface TrashBook {
  id: string
  title: string
  authors: string[]
  format: string
  coverPath: string | null
  deletedAt: string
  fileSize: number
}

export interface BookGroup {  id: string
  name: string
  sortOrder: number
  bookCount: number
}

export interface BookGroups {
  groups: BookGroup[]
  ungroupedCount: number
}

export interface BookDetail {
  id: string
  title: string
  subtitle: string | null
  authors: string[]
  publisher: string | null
  publishedAt: string | null
  language: string | null
  description: string | null
  coverPath: string | null
  format: string
  isFavorite: boolean
  createdAt: string
  updatedAt: string
}

export interface BookUpdateInput {
  id: string
  title: string
  subtitle?: string | null
  authors?: string[]
  publisher?: string | null
  publishedAt?: string | null
  language?: string | null
  description?: string | null
  coverPath?: string | null
  isFavorite?: boolean
}

export interface BookImportResult {
  taskId: string
  book: BookDetail
}

export interface BookChapter {
  id: string
  bookId: string
  parentId: string | null
  title: string
  href: string | null
  orderIndex: number
}

export interface BookFile {
  id: string
  bookId: string
  relativePath: string
  originalFilename: string
  fileFormat: string
  mimeType: string | null
  fileSize: number
  fileHash: string
  importedAt: string
}

export interface BookFileExport {
  path: string
  bytes: number
}

export interface ReadingProgress {
  bookId: string
  locatorJson: string
  progressPercent: number
  lastReadAt: string
  updatedAt: string
}

export interface DailyReading {
  date: string
  seconds: number
}

export interface BookReadingStat {
  bookId: string
  title: string
  seconds: number
  sessions: number
  characters: number
  pages: number
  progressPercent: number
  lastReadAt: string | null
}

export interface ContentCounts {
  books: number
  booksStarted: number
  booksFinished: number
  excerpts: number
  notes: number
  tags: number
  highlights: number
  bookmarks: number
}

export interface RecentReading {
  bookId: string
  title: string
  progressPercent: number
  lastReadAt: string
}

export interface ReadingGoal {
  period: string
  targetSeconds: number
}

export interface HourlyReading {
  hour: number
  seconds: number
}

export interface FormatReadingStat {
  format: string
  seconds: number
  characters: number
  pages: number
  sessions: number
  readingSpeed: number
}

export interface ReadingStats {
  totalSeconds: number
  todaySeconds: number
  weekSeconds: number
  monthSeconds: number
  activeDays: number
  streakDays: number
  longestStreakDays: number
  averagePerActiveDaySeconds: number
  bestDay: DailyReading | null
  totalCharacters: number
  totalPages: number
  readingSpeed: number
  todayCharacters: number
  todayReadingSpeed: number
  totalSessions: number
  goals: ReadingGoal[]
  hourly: HourlyReading[]
  formatStats: FormatReadingStat[]
  counts: ContentCounts
  daily: DailyReading[]
  bookStats: BookReadingStat[]
  recentBooks: RecentReading[]
}

export interface DailyWriting {
  date: string
  characters: number
  seconds: number
}

export interface HourlyWriting {
  hour: number
  characters: number
  seconds: number
}

export interface WorkWritingStat {
  workId: string
  title: string
  wordCount: number
  characters: number
  seconds: number
  sessions: number
  lastWrittenAt: string | null
}

export interface WritingStats {
  totalSeconds: number
  todaySeconds: number
  weekSeconds: number
  monthSeconds: number
  totalCharacters: number
  todayCharacters: number
  weekCharacters: number
  monthCharacters: number
  activeDays: number
  streakDays: number
  longestStreakDays: number
  averagePerActiveDayCharacters: number
  bestDay: DailyWriting | null
  writingSpeed: number
  todayWritingSpeed: number
  totalSessions: number
  currentWords: number
  hourly: HourlyWriting[]
  daily: DailyWriting[]
  workStats: WorkWritingStat[]
}

export interface Bookmark {
  id: string
  bookId: string
  locatorJson: string
  label: string | null
  createdAt: string
}

export interface RecentBook {
  bookId: string
  title: string
  format: string
  progressPercent: number
  lastReadAt: string
}

export interface HighlightAnnotation {
  id: string
  highlightId: string
  bookId: string
  content: string
  createdAt: string
  updatedAt: string
}

export interface Highlight {
  id: string
  bookId: string
  locatorJson: string
  selectedText: string
  color: string | null
  createdAt: string
  updatedAt: string
  annotations: HighlightAnnotation[]
}

export interface CitedNote {
  id: string
  title: string | null
}

export interface ExcerptExportResult {
  count: number
  path: string
}

export interface TermHighlight {
  id: string
  bookId: string | null
  color: string
  terms: string[]
  createdAt: string
  updatedAt: string
}

export interface ReaderNote {
  id: string
  bookId: string
  locatorJson: string
  quote: string
  content: string
  createdAt: string
  updatedAt: string
}

export type ReaderBackgroundFill = 'cover' | 'contain' | 'tile'

export interface ReaderBackgroundSlot {
  relativePath: string | null
  opacity: number
  fill: ReaderBackgroundFill
  blur: number
}

export interface ReaderBackground {
  enabled: boolean
  light: ReaderBackgroundSlot
  dark: ReaderBackgroundSlot
}

export interface ReaderBackgroundState {
  global: ReaderBackground
  book: ReaderBackground | null
}

export type WriterBackgroundFill = 'cover' | 'contain' | 'tile'

export interface WriterBackgroundSlot {
  relativePath: string | null
  opacity: number
  fill: WriterBackgroundFill
  blur: number
}

export interface WriterBackground {
  enabled: boolean
  light: WriterBackgroundSlot
  dark: WriterBackgroundSlot
}

export interface AppearanceBackground {
  relativePath: string | null
}

export interface LibraryMigration {
  targetPath: string
  files: number
  bytes: number
  requiresRestart: boolean
  sourceRemovalScheduled: boolean
}

export interface SystemMigration {
  targetPath: string
  databaseBytes: number
  backupFiles: number
  backupBytes: number
  requiresRestart: boolean
  sourceRemovalScheduled: boolean
}

export interface ContentColorSettings {
  enabled: boolean
  quote: boolean
  bracket: boolean
  punctuation: boolean
  number: boolean
  english: boolean
  marker: boolean
  quoteColor: string
  bracketColor: string
  punctuationColor: string
  numberColor: string
  englishColor: string
  markerColor: string
}

export interface Excerpt {
  id: string
  bookId: string | null
  documentId: string | null
  chapterId: string | null
  locatorJson: string | null
  content: string
  note: string | null
  bookTitle: string | null
  bookFormat: string | null
  createdAt: string
  updatedAt: string
  tags: Tag[]
  citedBy: CitedNote[]
}

export interface Tag {
  id: string
  name: string
  createdAt: string
}

export interface TagUsage extends Tag {
  count: number
}

export interface CitedExcerpt {
  id: string
  bookId: string | null
  locatorJson: string | null
  content: string
  bookTitle: string | null
  bookFormat: string | null
}

export interface Note {
  id: string
  title: string | null
  content: string
  createdAt: string
  updatedAt: string
  tags: Tag[]
  citations: CitedExcerpt[]
}

export type TaskStatus = 'pending' | 'running' | 'completed' | 'failed' | 'cancelled'

export interface TaskSnapshot {
  id: string
  kind: string
  status: TaskStatus
  processed: number
  total: number | null
  message: string | null
}

export interface DocumentFolder {
  id: string
  workId: string | null
  parentId: string | null
  name: string
  sortOrder: number
  documentCount: number
  createdAt: string
  updatedAt: string
}

export interface DocumentSummary {
  id: string
  workId: string | null
  folderId: string | null
  title: string
  wordCount: number
  revision: number
  sortOrder: number
  preview: string
  createdAt: string
  updatedAt: string
  deletedAt: string | null
}

export interface RecentDocument {
  id: string
  workId: string
  workTitle: string
  title: string
  preview: string
  wordCount: number
  updatedAt: string
}

export interface DocumentTreeItem {
  id: string
  workId: string
  folderId: string | null
  title: string
  sortOrder: number
  wordCount: number
  createdAt: string
  updatedAt: string
}

/** 大纲分类；「角色设定」由角色绑定派生，不直接写入。 */
export type OutlineCategory = 'work' | 'volume' | 'chapter' | 'idea' | 'character' | 'other'

export interface OutlineDocument {
  id: string
  workId: string
  title: string
  category: OutlineCategory
  wordCount: number
  sortOrder: number
  createdAt: string
  updatedAt: string
}

/** 伏笔状态：待埋下 → 待回收 → 已回收。 */
export type ForeshadowStatus = 'unplanted' | 'planted' | 'recovered'

/** 正文位置锚点；用于从伏笔回到埋下 / 回收原文。 */
export interface ForeshadowLocator {
  documentId: string
  documentTitle: string
  from: number
  to: number
  text: string
}

export interface Foreshadow {
  id: string
  workId: string
  title: string
  description: string
  status: ForeshadowStatus
  plantedLocator: ForeshadowLocator | null
  recoveredLocator: ForeshadowLocator | null
  sortOrder: number
  revision: number
  createdAt: string
  updatedAt: string
  deletedAt: string | null
}

export type WriterImportTextFormat = 'plain' | 'markdown'

export interface WriterImportChapterPreview {
  title: string
  text: string
  volumeTitle: string | null
}

export interface WriterImportPreview {
  title: string
  author: string | null
  description: string | null
  format: WriterImportTextFormat
  chapters: WriterImportChapterPreview[]
  warnings: string[]
}

export interface WriterImportSessionSummary {
  sessionId: string
  title: string
  author: string | null
  description: string | null
  format: WriterImportTextFormat
  totalChapters: number
  warnings: string[]
}

export interface WriterImportPreviewChapter {
  index: number
  title: string
  text: string
  volumeTitle: string | null
}

export interface WriterImportFinishResult {
  workId: string
  chapters: number
  documentIds: string[]
  appended: boolean
}

export interface WriterImportCommitChapter {
  title: string
  contentJson: Record<string, unknown>
  volumeTitle?: string | null
}

export interface BackupSummary {
  path: string
  bytes: number
  files: number
  createdAt: string
}

export interface BackupInspection {
  appVersion: string
  schemaVersion: string
  createdAt: string
  files: number
  bytes: number
  formatVersion: number
}

export interface RestorePreparation {
  requiresRestart: boolean
  files: number
  bytes: number
  createdAt: string
}

export type SearchResultKind =
  | 'book'
  | 'chapter'
  | 'document'
  | 'excerpt'
  | 'note'
  | 'memo'
  | 'character'

export interface SearchResult {
  kind: SearchResultKind
  id: string
  title: string
  snippet: string
  matchCount?: number | null
  bookId: string | null
  workId: string | null
  documentId: string | null
}

export interface DocumentSnapshotResult {
  skipped: boolean
  directory: string | null
  txtPath: string | null
  jsonPath: string | null
}

export interface DocumentVersionDetail {
  id: string
  documentId: string
  versionNumber: number
  isAuto: boolean
  changeSummary: string | null
  contentJson: Record<string, unknown>
  contentText: string
  wordCount: number
  createdAt: string
}

export interface DocumentHistoryStats {
  totalCount: number
  totalBytes: number
  autoCount: number
  manualCount: number
  documentCount: number
  documentBytes: number
  documentAutoCount: number
  documentManualCount: number
  oldestAt: string | null
  newestAt: string | null
}

export interface DocumentHistoryCleanupResult {
  removed: number
  freedBytes: number
}

export interface WriterWork {
  id: string
  title: string
  author: string | null
  description: string | null
  coverPath: string | null
  groupId: string | null
  sortOrder: number
  hiddenAt: string | null
  volumeCount: number
  chapterCount: number
  wordCount: number
  createdAt: string
  updatedAt: string
  deletedAt: string | null
}

export interface WriterWorkGroup {
  id: string
  name: string
  sortOrder: number
  hiddenAt: string | null
  createdAt: string
  updatedAt: string
}

export interface WriterFont {
  id: string
  name: string
  relativePath: string
  format: string
  sizeBytes: number
  createdAt: string
}

export interface WriterSound {
  id: string
  name: string
  relativePath: string
  format: string
  sizeBytes: number
  createdAt: string
}

export interface DocumentDetail extends DocumentSummary {
  contentJson: Record<string, unknown>
  contentText: string
}

export interface MemoSummary {
  id: string
  title: string
  preview: string
  wordCount: number
  revision: number
  createdAt: string
  updatedAt: string
  deletedAt: string | null
}

export interface MemoDetail extends MemoSummary {
  contentJson: Record<string, unknown>
  contentText: string
}

export interface MemoListPage {
  items: MemoSummary[]
  total: number
}

export interface MemoFileImport {
  title: string
  markdown: string
  warnings: string[]
}

export interface MemoDocxExport {
  path: string
  bytes: number
  warnings: string[]
}

export interface MemoEpubExport {
  path: string
  bytes: number
  warnings: string[]
}

export interface CharacterGroup {
  id: string
  workId: string
  name: string
  sortOrder: number
  createdAt: string
  updatedAt: string
}

export interface CharacterAlias {
  name: string
  recognize: boolean
}

export interface CharacterAttribute {
  key: string
  value: string
}

export interface CharacterSummary {
  id: string
  workId: string
  groupId: string | null
  name: string
  tagline: string
  aliases: CharacterAlias[]
  introPreview: string
  profileDocumentId: string | null
  color: string
  sortOrder: number
  revision: number
  createdAt: string
  updatedAt: string
  deletedAt: string | null
  tags: Tag[]
}

export interface CharacterDetail extends CharacterSummary {
  introJson: Record<string, unknown>
  introText: string
  attributes: CharacterAttribute[]
}

export interface CharacterAppearanceOverview {
  characterId: string
  documentCount: number
  totalCount: number
}

export interface CharacterAppearance {
  documentId: string
  documentTitle: string
  occurrenceCount: number
  firstOffset: number | null
}

export interface CharacterRelation {
  id: string
  workId: string
  fromCharacterId: string
  toCharacterId: string
  fromName: string
  toName: string
  /** from 对 to 的称谓。 */
  fromLabel: string
  /** to 对 from 的称谓，可为空。 */
  toLabel: string
  description: string
  sortOrder: number
  createdAt: string
  updatedAt: string
}

export interface DocumentVersionSummary {
  id: string
  documentId: string
  versionNumber: number
  isAuto: boolean
  changeSummary: string | null
  preview: string
  createdAt: string
}

export interface DocumentAsset {
  id: string
  documentId: string
  relativePath: string
  mimeType: string | null
  createdAt: string
}

export interface DocumentFolderDeleteResult {
  movedDocuments: number
}

export interface MarkdownFile {
  filename: string
  text: string
}

export interface MarkdownFolderExportResult {
  directory: string
  files: number
  bytes: number
}

export interface MarkdownExportResult {
  path: string
  bytes: number
}

export interface DocxExportResult {
  path: string
  bytes: number
  chapters: number
  warnings: string[]
}

export interface EpubExportResult {
  path: string
  bytes: number
  chapters: number
  warnings: string[]
}
