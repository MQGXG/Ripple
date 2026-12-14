import { describe, expect, it } from 'vitest'
import {
  clampPercentage,
  findActivePdfTocId,
  flattenToc,
  parseReaderLocator,
  pdfProgress,
} from '@/features/reader/services/readerUtils'
import {
  defaultReaderPreferences,
  normalizeReaderPreferences,
} from '@/features/reader/services/readerPreferences'
import {
  defaultChapterRules,
  previewChapterRule,
  splitTextChaptersWithRules,
} from '@/features/reader/services/chapterRules'
import { buildEpubReaderCss, readerFontStack } from '@/features/reader/services/readerStyles'
import {
  defaultSelectionActions,
  normalizeSelectionActions,
  readerSelectionActions,
} from '@/features/reader/services/selectionToolbar'
import {
  MAX_READER_WINDOWS,
  parseWindowBounds,
  readerWindowLabel,
} from '@/features/reader/services/readerWindows'
import { normalizeAutoScrollSpeed } from '@/features/reader/services/autoScroll'
import {
  normalizeRsvpWpm,
  rsvpWordDuration,
  splitRsvpWords,
} from '@/features/reader/services/rsvp'
import { findTextMatches, makeSnippet } from '@/features/reader/services/textSearch'
import {
  rangeFromTextOffsets,
  textContentLength,
  textOffsetAtPoint,
} from '@/features/reader/services/pdfText'
import {
  formatShortcut,
  isEditableTarget,
  matchesShortcut,
} from '@/features/reader/services/readerCommands'
import {
  deriveCustomBackgroundPalette,
  readerPaletteCssVars,
  readerPalettes,
  resolveReaderPalette,
} from '@/theme/readerPalettes'
import { contrastRatio } from '@/theme/colorMath'
import {
  isTextHeading,
  splitTextChapters,
  splitTextParagraphs,
  splitTextParagraphsWithRanges,
  textProgress,
} from '@/features/reader/services/textReader'
import {
  BookFileSchema,
  BookmarkSchema,
  ExcerptExportResultSchema,
  ExcerptListSchema,
  ExcerptSchema,
  HighlightListSchema,
  HighlightSchema,
  NoteListSchema,
  NoteSchema,
  ReadingProgressSchema,
  ReadingStatsSchema,
  ReaderBackgroundSchema,
  ReaderBackgroundStateSchema,
  ReaderNoteListSchema,
  ReaderNoteSchema,
  RecentBookSchema,
  TagSchema,
  TagUsageListSchema,
} from '@/services/ipc/schemas'
import {
  addDays,
  dateKey,
  formatNumber,
  formatReadingDuration,
  formatReadingSpeed,
  formatStatsDate,
  formatStatsPercent,
  parseDateKey,
  statsWeekdayLabel,
} from '@/features/stats/services/statsFormat'
import { applyContentColors } from '@/features/reader/services/termHighlights'
import {
  formatCitation,
  normalizeSelectedSearchQuery,
} from '@/features/reader/services/selectionActions'

describe('reader helpers', () => {
  it('clamps progress into the 0..1 range', () => {
    expect(clampPercentage(-1)).toBe(0)
    expect(clampPercentage(0.42)).toBe(0.42)
    expect(clampPercentage(2)).toBe(1)
    expect(clampPercentage(Number.NaN)).toBe(0)
  })

  it('flattens nested toc items with levels', () => {
    const toc = flattenToc([
      {
        id: 'a',
        href: 'a.xhtml',
        label: ' 第一章 ',
        subitems: [{ id: 'b', href: 'b.xhtml', label: '第一节' }],
      },
      { id: 'c', href: 'c.xhtml', label: '第二章' },
    ])

    expect(toc).toEqual([
      { id: 'a', label: '第一章', href: 'a.xhtml', level: 0 },
      { id: 'b', label: '第一节', href: 'b.xhtml', level: 1 },
      { id: 'c', label: '第二章', href: 'c.xhtml', level: 0 },
    ])
  })

  it('accepts book file and reading progress payloads', () => {
    const file = {
      id: 'file-1',
      bookId: 'book-1',
      relativePath: 'books/book-1/sample.epub',
      originalFilename: 'sample.epub',
      fileFormat: 'epub',
      mimeType: 'application/epub+zip',
      fileSize: 1024,
      fileHash: 'abc',
      importedAt: '2026-01-01T00:00:00Z',
    }
    const progress = {
      bookId: 'book-1',
      locatorJson: '{"type":"epub","cfi":"epubcfi(/6/2)"}',
      progressPercent: 0.42,
      lastReadAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
    }

    expect(BookFileSchema.parse(file)).toEqual(file)
    expect(ReadingProgressSchema.parse(progress)).toEqual(progress)
    expect(ReadingProgressSchema.safeParse({ ...progress, progressPercent: 1.5 }).success).toBe(
      false,
    )
  })

  it('recognizes text chapter headings without false positives', () => {
    expect(isTextHeading('第1章 献词')).toBe(true)
    expect(isTextHeading('第十二卷 风起')).toBe(true)
    expect(isTextHeading('Chapter 3')).toBe(true)
    expect(isTextHeading('他说：第一章写得不错。')).toBe(false)
    expect(isTextHeading('这是一个普通句子。')).toBe(false)
  })

  it('splits text by headings and drops the preamble', () => {
    const chapters = splitTextChapters(
      '书名：龙族\n作者：江南\n\n第1章 开始\n正文一\n\n第2章 继续\n正文二\n',
    )

    expect(chapters).toEqual([
      { title: '第1章 开始', content: '正文一' },
      { title: '第2章 继续', content: '正文二' },
    ])
  })

  it('falls back to a single text chapter without headings', () => {
    const chapters = splitTextChapters('第一行\n第二行\n')
    expect(chapters).toEqual([{ title: '全文', content: '第一行\n第二行' }])
  })

  it('splits text chapters into paragraphs for spacing', () => {
    expect(splitTextParagraphs('第一段\n\n第二段\n第三段')).toEqual(['第一段', '第二段\n第三段'])
    expect(splitTextParagraphs('第一行\n第二行')).toEqual(['第一行', '第二行'])
    expect(splitTextParagraphs('  \n ')).toEqual([])
  })

  it('keeps source offsets when splitting text paragraphs', () => {
    expect(splitTextParagraphsWithRanges('第一段\n\n第二段\n第三段')).toEqual([
      { text: '第一段', start: 0, end: 3 },
      { text: '第二段\n第三段', start: 5, end: 12 },
    ])
    expect(splitTextParagraphsWithRanges('第一行\n第二行')).toEqual([
      { text: '第一行', start: 0, end: 3 },
      { text: '第二行', start: 4, end: 7 },
    ])
  })

  it('computes text progress from chapter index and scroll ratio', () => {
    expect(textProgress(0, 4, 0, 1000, 500)).toBe(0)
    expect(textProgress(1, 4, 250, 1000, 500)).toBeCloseTo(0.375, 6)
    expect(textProgress(3, 4, 500, 1000, 500)).toBe(1)
    expect(textProgress(0, 0, 0, 0, 0)).toBe(0)
  })

  it('accepts bookmark and recent reading payloads', () => {
    const bookmark = {
      id: 'bookmark-1',
      bookId: 'book-1',
      locatorJson: '{"type":"pdf","page":2}',
      label: '第 2 / 2 页',
      createdAt: '2026-01-01T00:00:00Z',
    }
    const recent = {
      bookId: 'book-1',
      title: '龙族',
      format: 'txt',
      progressPercent: 0.42,
      lastReadAt: '2026-01-01T00:00:00Z',
    }

    expect(BookmarkSchema.parse(bookmark)).toEqual(bookmark)
    expect(RecentBookSchema.parse(recent)).toEqual(recent)
    expect(RecentBookSchema.safeParse({ ...recent, progressPercent: -0.1 }).success).toBe(false)
  })

  it('accepts highlight and annotation payloads', () => {
    const annotation = {
      id: 'annotation-1',
      highlightId: 'highlight-1',
      bookId: 'book-1',
      content: '我的批注',
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
    }
    const highlight = {
      id: 'highlight-1',
      bookId: 'book-1',
      locatorJson: '{"type":"epub","cfi":"epubcfi(/6/2!/4/2,/1:0,/1:8)"}',
      selectedText: '被选中的文字',
      color: 'yellow',
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
      annotations: [annotation],
    }

    expect(HighlightSchema.parse(highlight)).toEqual(highlight)
    expect(HighlightListSchema.parse([highlight])).toEqual([highlight])
    expect(HighlightSchema.safeParse({ ...highlight, selectedText: '' }).success).toBe(true)
  })

  it('accepts excerpt payloads from the reader and knowledge view', () => {
    const tag = { id: 'tag-1', name: '重点', createdAt: '2026-01-02T00:00:00Z' }
    const excerpt = {
      id: 'excerpt-1',
      bookId: 'book-1',
      documentId: null,
      chapterId: null,
      locatorJson: '{"type":"text","chapter":0,"offset":1,"length":4}',
      content: '一段摘录',
      note: '备注',
      bookTitle: '观澜',
      bookFormat: 'txt',
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
      tags: [tag],
      citedBy: [{ id: 'note-1', title: '阅读方法' }],
    }

    expect(TagSchema.parse(tag)).toEqual(tag)
    expect(ExcerptSchema.parse(excerpt)).toEqual(excerpt)
    expect(ExcerptListSchema.parse([excerpt])).toEqual([excerpt])
    expect(ExcerptSchema.safeParse({ ...excerpt, content: '' }).success).toBe(true)
    expect(ExcerptSchema.safeParse({ ...excerpt, locatorJson: null }).success).toBe(true)
    expect(ExcerptSchema.safeParse({ ...excerpt, tags: undefined }).success).toBe(false)
    expect(ExcerptSchema.safeParse({ ...excerpt, citedBy: undefined }).success).toBe(false)
    expect(ExcerptExportResultSchema.parse({ count: 3, path: 'C:/tmp/excerpts.md' })).toEqual({
      count: 3,
      path: 'C:/tmp/excerpts.md',
    })
    expect(ExcerptExportResultSchema.safeParse({ count: -1, path: '' }).success).toBe(false)

    const usage = { ...tag, count: 2 }
    expect(TagUsageListSchema.parse([usage])).toEqual([usage])
    expect(TagUsageListSchema.safeParse([{ ...tag, count: -1 }]).success).toBe(false)
  })

  it('accepts note payloads from the knowledge view', () => {
    const tag = { id: 'tag-1', name: '方法', createdAt: '2026-01-02T00:00:00Z' }
    const note = {
      id: 'note-1',
      title: '阅读方法',
      content: '# 标题\n\n正文',
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-02T00:00:00Z',
      tags: [tag],
      citations: [
        {
          id: 'excerpt-1',
          bookId: 'book-1',
          locatorJson: '{"type":"text","chapter":0,"offset":1,"length":4}',
          content: '一段摘录',
          bookTitle: '观澜',
          bookFormat: 'txt',
        },
      ],
    }

    expect(NoteSchema.parse(note)).toEqual(note)
    expect(NoteListSchema.parse([note])).toEqual([note])
    expect(NoteSchema.safeParse({ ...note, title: null }).success).toBe(true)
    expect(NoteSchema.safeParse({ ...note, content: '' }).success).toBe(true)
    expect(NoteSchema.safeParse({ ...note, tags: undefined }).success).toBe(false)
    expect(NoteSchema.safeParse({ ...note, citations: undefined }).success).toBe(false)
    expect(NoteSchema.safeParse({ ...note, updatedAt: undefined }).success).toBe(false)
  })

  it('accepts reading stats payloads and formats durations', () => {
    const stats = {
      totalSeconds: 3720,
      todaySeconds: 600,
      weekSeconds: 1800,
      monthSeconds: 2400,
      activeDays: 3,
      streakDays: 2,
      longestStreakDays: 4,
      averagePerActiveDaySeconds: 1240,
      bestDay: { date: '2026-12-06', seconds: 1200 },
      totalCharacters: 12000,
      totalPages: 19,
      readingSpeed: 600.5,
      todayCharacters: 3000,
      todayReadingSpeed: 650,
      totalSessions: 8,
      goals: [
        { period: 'day', targetSeconds: 1800 },
        { period: 'week', targetSeconds: 7200 },
        { period: 'month', targetSeconds: 0 },
      ],
      hourly: [
        { hour: 0, seconds: 0 },
        { hour: 9, seconds: 600 },
        { hour: 23, seconds: 0 },
      ],
      formatStats: [
        {
          format: 'txt',
          seconds: 3600,
          characters: 12000,
          pages: 0,
          sessions: 6,
          readingSpeed: 600,
        },
      ],
      counts: {
        books: 4,
        booksStarted: 2,
        booksFinished: 1,
        excerpts: 10,
        notes: 5,
        tags: 3,
        highlights: 8,
        bookmarks: 2,
      },
      daily: [
        { date: '2026-12-05', seconds: 600 },
        { date: '2026-12-06', seconds: 1200 },
      ],
      bookStats: [
        {
          bookId: 'book-1',
          title: '观澜',
          seconds: 3600,
          sessions: 6,
          characters: 12000,
          pages: 19,
          progressPercent: 0.42,
          lastReadAt: '2026-12-06T00:00:00Z',
        },
      ],
      recentBooks: [
        {
          bookId: 'book-1',
          title: '观澜',
          progressPercent: 0.42,
          lastReadAt: '2026-12-06T00:00:00Z',
        },
      ],
    }

    expect(ReadingStatsSchema.parse(stats)).toEqual(stats)
    expect(ReadingStatsSchema.safeParse({ ...stats, totalSeconds: -1 }).success).toBe(false)
    expect(ReadingStatsSchema.safeParse({ ...stats, counts: undefined }).success).toBe(false)

    expect(formatReadingDuration(0)).toBe('0 分钟')
    expect(formatReadingDuration(42)).toBe('42 秒')
    expect(formatReadingDuration(600)).toBe('10 分钟')
    expect(formatReadingDuration(3720)).toBe('1 小时 2 分')
    expect(formatReadingDuration(7200)).toBe('2 小时')
    expect(formatStatsDate('2026-12-06')).toBe('12-06')
    expect(statsWeekdayLabel('2026-12-06')).toBe('日')
    expect(formatStatsPercent(0.426)).toBe('43%')
    expect(formatStatsPercent(2)).toBe('100%')
    expect(formatReadingSpeed(0)).toBe('—')
    expect(formatReadingSpeed(600)).toBe('600 字/分钟')
    expect(formatNumber(12345)).toBe('12,345')
    expect(dateKey(new Date(2026, 11, 6))).toBe('2026-12-06')
    expect(dateKey(addDays(parseDateKey('2026-12-31'), 1))).toBe('2027-01-01')
  })

  it('applies term highlights with book scope taking precedence', () => {
    const registry = new Map<string, { ranges: Range[] }>()
    class FakeHighlight {
      ranges: Range[]

      constructor(...ranges: Range[]) {
        this.ranges = ranges
      }
    }

    Object.defineProperty(window, 'CSS', {
      value: { highlights: registry },
      configurable: true,
    })
    Object.defineProperty(window, 'Highlight', {
      value: FakeHighlight,
      configurable: true,
    })

    const root = document.createElement('div')
    root.innerHTML = '<p>路明非走进卡塞尔学院，路明非抬头。</p>'
    document.body.append(root)

    const groups = [
      {
        id: 'global',
        bookId: null,
        color: 'azure',
        terms: ['卡塞尔学院', '路明非'],
        createdAt: '2026-01-01T00:00:00Z',
        updatedAt: '2026-01-01T00:00:00Z',
      },
      {
        id: 'book',
        bookId: 'book-1',
        color: 'cinnabar',
        terms: ['路明非'],
        createdAt: '2026-01-01T00:00:00Z',
        updatedAt: '2026-01-01T00:00:00Z',
      },
    ]

    const result = applyContentColors(root, groups, {
      enabled: true,
      quote: false,
      bracket: false,
      punctuation: false,
      number: false,
      english: false,
      marker: false,
      quoteColor: 'cinnabar',
      bracketColor: 'azure',
      punctuationColor: 'teal',
      numberColor: 'amber',
      englishColor: 'indigo',
      markerColor: 'plum',
    })

    expect(result.terms).toBe(2)
    expect(result.ranges).toBe(3)
    expect(registry.get('ripple-term-cinnabar')?.ranges.length).toBe(2)
    expect(registry.get('ripple-term-azure')?.ranges.length).toBe(1)

    root.remove()
  })

  it('applies semantic content colors by category', () => {
    const registry = new Map<string, { ranges: Range[] }>()
    class FakeHighlight {
      ranges: Range[]

      constructor(...ranges: Range[]) {
        this.ranges = ranges
      }
    }

    Object.defineProperty(window, 'CSS', {
      value: { highlights: registry },
      configurable: true,
    })
    Object.defineProperty(window, 'Highlight', {
      value: FakeHighlight,
      configurable: true,
    })

    const root = document.createElement('div')
    root.innerHTML = '<p>“你好，Ripple 2026。”</p>'
    document.body.append(root)

    const result = applyContentColors(root, [], {
      enabled: true,
      quote: true,
      bracket: true,
      punctuation: true,
      number: true,
      english: true,
      marker: true,
      quoteColor: 'cinnabar',
      bracketColor: 'azure',
      punctuationColor: 'teal',
      numberColor: 'amber',
      englishColor: 'indigo',
      markerColor: 'plum',
    })

    expect(result.categories.quote).toBeGreaterThan(0)
    expect(result.categories.punctuation).toBeGreaterThan(0)
    expect(result.categories.number).toBeGreaterThan(0)
    expect(result.categories.english).toBeGreaterThan(0)
    expect(registry.size).toBeGreaterThanOrEqual(4)

    root.remove()
  })

  it('matches quotes across text nodes and uses custom category colors', () => {
    const registry = new Map<string, { ranges: Range[] }>()
    class FakeHighlight {
      ranges: Range[]

      constructor(...ranges: Range[]) {
        this.ranges = ranges
      }
    }

    Object.defineProperty(window, 'CSS', {
      value: { highlights: registry },
      configurable: true,
    })
    Object.defineProperty(window, 'Highlight', {
      value: FakeHighlight,
      configurable: true,
    })

    const root = document.createElement('div')
    root.innerHTML = '<p><span>“你</span><span>好”</span></p>'
    document.body.append(root)

    const result = applyContentColors(root, [], {
      enabled: true,
      quote: true,
      bracket: false,
      punctuation: false,
      number: false,
      english: false,
      marker: false,
      quoteColor: 'rose',
      bracketColor: 'azure',
      punctuationColor: 'teal',
      numberColor: 'amber',
      englishColor: 'indigo',
      markerColor: 'plum',
    })

    expect(result.categories.quote).toBeGreaterThan(0)
    expect(registry.get('ripple-term-rose')?.ranges[0]?.toString()).toBe('你好')

    root.remove()
  })

  it('accepts reader note payloads', () => {
    const note = {
      id: 'reader-note-1',
      bookId: 'book-1',
      locatorJson: '{"type":"text","chapter":0,"offset":1,"length":4}',
      quote: '一段原文',
      content: '我的想法',
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
    }

    expect(ReaderNoteSchema.parse(note)).toEqual(note)
    expect(ReaderNoteListSchema.parse([note])).toEqual([note])
    expect(ReaderNoteSchema.safeParse({ ...note, quote: undefined }).success).toBe(false)
    expect(ReaderNoteSchema.safeParse({ ...note, content: '' }).success).toBe(true)
  })

  it('normalizes selected search queries and formats citations', () => {
    expect(normalizeSelectedSearchQuery('  路明非  抬起头  ')).toBe('路明非 抬起头')
    expect(normalizeSelectedSearchQuery('a'.repeat(120)).length).toBe(100)
    expect(formatCitation('一段原文', '龙族', '第 2 章')).toBe(
      '一段原文\n\n——《龙族》 · 第 2 章',
    )
    expect(formatCitation('一段原文', ' ', null)).toBe('一段原文\n\n——《未知书籍》')
  })

  it('derives readable palettes for custom reader backgrounds', () => {
    const base = resolveReaderPalette('paper', 'light')
    const dark = deriveCustomBackgroundPalette(base, '#101418')
    const light = deriveCustomBackgroundPalette(base, '#f5ebd8')

    expect(dark.background).toBe('#101418')
    expect(light.background).toBe('#f5ebd8')
    expect(contrastRatio(dark.text, dark.background)).toBeGreaterThanOrEqual(4.5)
    expect(contrastRatio(light.text, light.background)).toBeGreaterThanOrEqual(4.5)
    expect(contrastRatio(dark.accent, dark.background)).toBeGreaterThanOrEqual(3)
    expect(contrastRatio(light.accent, light.background)).toBeGreaterThanOrEqual(3)
    expect(deriveCustomBackgroundPalette(base, 'invalid').background).toBe(base.background)
  })

  it('normalizes reader preferences and clamps unsafe values', () => {    expect(normalizeReaderPreferences(null)).toEqual(defaultReaderPreferences)

    const normalized = normalizeReaderPreferences({
      fontFamily: 'unknown',
      fontSize: 100,
      letterSpacing: 99,
      lineHeight: 0.1,
      pageWidth: 1,
      horizontalInset: 1,
      verticalInset: 999,
      paragraphSpacing: 99,
      firstLineIndent: 99,
      wordSpacing: 99,
      textAlign: 'unknown',
      paletteId: 'missing',
      appearanceMode: 'unknown',
      pdfZoom: 99,
      pdfRotation: -90,
    })

    expect(normalized.fontSize).toBe(30)
    expect(normalized.letterSpacing).toBe(4)
    expect(normalized.lineHeight).toBe(1.4)
    expect(normalized.horizontalInset).toBe(8)
    expect(normalized.verticalInset).toBe(160)
    expect(normalized.pageWidth).toBe(520)
    expect(normalized.paragraphSpacing).toBe(1.6)
    expect(normalized.firstLineIndent).toBe(4)
    expect(normalized.wordSpacing).toBe(8)
    expect(normalized.pdfZoom).toBe(3)
    expect(normalized.pdfRotation).toBe(270)
    expect(normalizeReaderPreferences({ pdfZoom: 0.1 }).pdfZoom).toBe(0.5)
    expect(normalizeReaderPreferences({ pdfZoom: 1.1 }).pdfZoom).toBe(1)
    expect(normalizeReaderPreferences({ pdfRotation: 180 }).pdfRotation).toBe(180)
    expect(normalizeReaderPreferences({ pdfRotation: 450 }).pdfRotation).toBe(90)
    expect(normalizeReaderPreferences({ pdfRotation: '90' }).pdfRotation).toBe(0)
    // 首行缩进默认 2 字符，显式 0 保持顶格。
    expect(normalizeReaderPreferences({}).firstLineIndent).toBe(2)
    expect(normalizeReaderPreferences({ firstLineIndent: 0 }).firstLineIndent).toBe(0)
    // 翻页布局默认单页，非法值回退单页。
    expect(normalizeReaderPreferences(null).readerSpread).toBe('single')
    expect(normalizeReaderPreferences({ readerSpread: 'double' }).readerSpread).toBe('double')
    expect(normalizeReaderPreferences({ readerSpread: 'triple' }).readerSpread).toBe('single')
    expect(
      normalizeReaderPreferences({
        customBackgroundEnabled: true,
        customBackgroundColor: '#123456',
      }),
    ).toMatchObject({
      customBackgroundEnabled: true,
      customBackgroundColor: '#123456',
    })
    expect(
      normalizeReaderPreferences({ customBackgroundColor: 'not-a-color' }).customBackgroundColor,
    ).toBe(defaultReaderPreferences.customBackgroundColor)
    expect(normalizeReaderPreferences({ customBackgroundOpacity: 0 }).customBackgroundOpacity).toBe(
      0.05,
    )
    expect(normalizeReaderPreferences({ customBackgroundOpacity: 2 }).customBackgroundOpacity).toBe(
      1,
    )
    expect(
      normalizeReaderPreferences({ customBackgroundOpacity: 'clear' }).customBackgroundOpacity,
    ).toBe(defaultReaderPreferences.customBackgroundOpacity)
    expect(normalizeReaderPreferences({ appearanceMode: 'independent' }).appearanceMode).toBe(
      'independent',
    )
    expect(normalizeReaderPreferences({ appearanceMode: 'weird' }).appearanceMode).toBe('follow')
    expect(normalizeReaderPreferences({ appearanceSide: 'dark' }).appearanceSide).toBe('dark')
    expect(normalizeReaderPreferences({ appearanceSide: 'weird' }).appearanceSide).toBe('light')
    expect(normalizeReaderPreferences({ chromeOpacity: 0.72 }).chromeOpacity).toBe(0.7)
    expect(normalizeReaderPreferences({ sidebarOpacity: -1 }).sidebarOpacity).toBe(0)
    expect(normalizeReaderPreferences({ chromeColor: '#ABCDEF' }).chromeColor).toBe('#abcdef')
    expect(normalizeReaderPreferences({ chromeColor: 'bad' }).chromeColor).toBeNull()
    expect(normalizeReaderPreferences({ sidebarColor: '#123456' }).sidebarColor).toBe('#123456')
    expect(normalizeReaderPreferences({ sidebarColor: 42 }).sidebarColor).toBeNull()
    expect(normalizeReaderPreferences({ readingRuler: true }).readingRuler).toBe(true)
    expect(normalizeReaderPreferences({ readingRuler: 'yes' }).readingRuler).toBe(false)
    expect(normalizeReaderPreferences({ readerFlow: 'scrolled' }).readerFlow).toBe('scrolled')
    expect(normalizeReaderPreferences({ readerFlow: 'weird' }).readerFlow).toBe('paginated')
    expect(normalizeReaderPreferences({ autoNextChapter: false }).autoNextChapter).toBe(false)
    expect(normalizeReaderPreferences({ autoNextChapter: 'yes' }).autoNextChapter).toBe(true)
    expect(normalizeReaderPreferences({ autoScrollSpeed: 9 }).autoScrollSpeed).toBe(3)
    expect(normalizeReaderPreferences({ autoScrollSpeed: 0.1 }).autoScrollSpeed).toBe(0.5)
    expect(normalizeReaderPreferences({ autoScrollSpeed: 1.2 }).autoScrollSpeed).toBe(1)
    expect(normalizeAutoScrollSpeed(undefined)).toBe(1)
    expect(normalizeRsvpWpm(99)).toBe(100)
    expect(normalizeRsvpWpm(1210)).toBe(1200)
    expect(normalizeRsvpWpm(undefined)).toBe(300)
    expect(normalizeReaderPreferences({ rsvpWpm: 9999 }).rsvpWpm).toBe(1200)
    expect(normalizeReaderPreferences({ rsvpWpm: 'fast' }).rsvpWpm).toBe(300)
    expect(normalizeReaderPreferences({ rsvpFontSize: 9 }).rsvpFontSize).toBe(6)
    expect(normalizeReaderPreferences({ rsvpFontSize: 1 }).rsvpFontSize).toBe(2)
    expect(normalizeReaderPreferences({ rsvpPunctuationPause: 500 }).rsvpPunctuationPause).toBe(
      200,
    )

    const sentenceWord = { text: '你好。', start: 0, end: 3, pivot: 0 }
    expect(rsvpWordDuration(sentenceWord, 300, 0)).toBe(200)
    expect(rsvpWordDuration(sentenceWord, 300, 100)).toBe(300)

    const words = splitRsvpWords('路明非走进卡塞尔学院。Hello world!')
    expect(words.length).toBeGreaterThan(3)
    expect(words.every((word) => word.start >= 0 && word.end > word.start)).toBe(true)
    expect(words.map((word) => word.text).join('')).toContain('路明非')
    expect(normalizeReaderPreferences({ fontFamily: 'mono' }).fontFamily).toBe('mono')
    expect(normalizeReaderPreferences({ fontWeight: 600 }).fontWeight).toBe(600)
    expect(normalizeReaderPreferences({ fontWeight: 700 }).fontWeight).toBe(400)
    expect(normalizeReaderPreferences({ overrideBookFont: false }).overrideBookFont).toBe(false)
    expect(normalizeReaderPreferences({ hideScrollbar: true }).hideScrollbar).toBe(true)
    expect(normalizeReaderPreferences({ autoHideCursor: true }).autoHideCursor).toBe(true)
    expect(normalizeReaderPreferences({ reverseWheel: true }).reverseWheel).toBe(true)
    expect(normalizeReaderPreferences({ copyWithCitation: true }).copyWithCitation).toBe(true)
    expect(normalizeReaderPreferences({}).selectionActions).toEqual(defaultSelectionActions)
    expect(
      normalizeReaderPreferences({ selectionActions: ['note', 'copy', 'unknown'] }).selectionActions,
    ).toEqual(['copy', 'note'])
    expect(normalized.fontFamily).toBe(defaultReaderPreferences.fontFamily)
    expect(normalized.textAlign).toBe(defaultReaderPreferences.textAlign)
    expect(normalized.paletteId).toBe(defaultReaderPreferences.paletteId)
    expect(normalized.appearanceMode).toBe(defaultReaderPreferences.appearanceMode)
    expect(normalized.appearanceSide).toBe(defaultReaderPreferences.appearanceSide)
    expect(normalized.chromePinned).toBe(defaultReaderPreferences.chromePinned)
  })

  it('builds reader window labels and validates window bounds', () => {
    expect(readerWindowLabel('abc-123')).toBe('reader-abc-123')
    expect(() => readerWindowLabel('../escape')).toThrow()

    const bounds = parseWindowBounds({
      'abc-123': { x: -100, y: 20, width: 900, height: 700 },
      bad: { x: 'x', y: 0, width: 900, height: 700 },
      tiny: { x: 0, y: 0, width: 10, height: 10 },
    })

    expect(bounds).toEqual({
      'abc-123': { x: -100, y: 20, width: 900, height: 700 },
    })
    expect(MAX_READER_WINDOWS).toBe(3)
  })

  it('validates reader background settings', () => {
    const slot = {
      relativePath: 'backgrounds/a.png',
      opacity: 0.4,
      fill: 'tile',
      blur: 8,
    }
    const settings = { enabled: true, light: slot, dark: { ...slot, relativePath: null } }
    expect(ReaderBackgroundSchema.parse(settings)).toEqual(settings)
    expect(
      ReaderBackgroundSchema.safeParse({ ...settings, light: { ...slot, fill: 'stretch' } }).success,
    ).toBe(false)
    expect(
      ReaderBackgroundSchema.safeParse({ ...settings, light: { ...slot, opacity: 2 } }).success,
    ).toBe(false)
    expect(
      ReaderBackgroundSchema.safeParse({ ...settings, dark: { ...slot, blur: 30 } }).success,
    ).toBe(false)
    expect(
      ReaderBackgroundStateSchema.parse({ global: settings, book: null }).book,
    ).toBeNull()
  })

  it('normalizes selection toolbar actions', () => {
    expect(normalizeSelectionActions(undefined)).toEqual(defaultSelectionActions)
    expect(normalizeSelectionActions(['note', 'copy', 'note', 'bogus'])).toEqual(['copy', 'note'])
    expect(normalizeSelectionActions([])).toEqual([])
    expect(readerSelectionActions.map((action) => action.id)).toEqual(defaultSelectionActions)
  })

  it('ships complete reader palettes for both theme sides', () => {
    expect(readerPalettes.length).toBeGreaterThanOrEqual(4)

    for (const palette of readerPalettes) {
      for (const side of [palette.light, palette.dark]) {
        expect(side.background).toMatch(/^#[0-9a-f]{6}$/)
        expect(side.text).toMatch(/^#[0-9a-f]{6}$/)
        expect(side.accent).toMatch(/^#[0-9a-f]{6}$/)
        expect(side.highlight.yellow).toMatch(/^#[0-9a-f]{6}$/)
        expect(side.highlight.green).toMatch(/^#[0-9a-f]{6}$/)
        expect(side.highlight.blue).toMatch(/^#[0-9a-f]{6}$/)
        expect(side.highlight.pink).toMatch(/^#[0-9a-f]{6}$/)
      }
    }
  })

  it('resolves reader palette for the requested theme side', () => {
    const light = resolveReaderPalette('eye', 'light')
    const dark = resolveReaderPalette('eye', 'dark')

    expect(light.background).not.toBe(dark.background)
    expect(light.highlight.yellow).not.toBe(dark.highlight.yellow)

    const vars = readerPaletteCssVars(light)
    expect(vars['--ripple-canvas']).toBe(light.background)
    expect(vars['--ripple-highlight-yellow']).toBe(light.highlight.yellow)
  })

  it('builds epub css with reader typography and colors', () => {
    const colors = resolveReaderPalette('paper', 'dark')
    const css = buildEpubReaderCss({
      background: colors.background,
      text: colors.text,
      heading: colors.heading,
      accent: colors.accent,
      selection: colors.selection,
      fontFamily: readerFontStack('serif'),
      fontSize: 20,
      fontWeight: 500,
      overrideBookFont: true,
      letterSpacing: 0.5,
      wordSpacing: 1.5,
      lineHeight: 2,
      pageWidth: 680,
      horizontalInset: 24,
      verticalInset: 20,
      paragraphSpacing: 1,
      firstLineIndent: 2,
      textAlign: 'justify',
      cjkWrapOptimize: true,
      hideScrollbar: true,
      transparentBackground: true,
      topInset: 56,
      bottomInset: 44,
    })

    expect(css).toContain('background-color: transparent')
    expect(css).toContain('font-size: 20px')
    expect(css).toContain('font-weight: 500')
    expect(css).toContain('font-family:')
    expect(css).toContain('scrollbar-width: none')
    expect(css).toContain('::-webkit-scrollbar')
    expect(css).toContain('letter-spacing: 0.5px')
    expect(css).toContain('word-spacing: 1.5px')
    expect(css).toContain('text-indent: 2em')
    expect(css).toContain('line-height: 2')
    expect(css).toContain('max-width: 680px')
    expect(css).toContain('padding-left: 24px')
    expect(css).toContain('text-align: justify')
    expect(css).toContain('padding-top: 56px')
    expect(css).toContain('padding-bottom: 44px')
    expect(css).toContain('line-break: strict')
    expect(css).toContain('::selection')
  })

  it('omits book font and scrollbar rules when disabled', () => {
    const colors = resolveReaderPalette('paper', 'light')
    const css = buildEpubReaderCss({
      background: colors.background,
      text: colors.text,
      heading: colors.heading,
      accent: colors.accent,
      selection: colors.selection,
      fontFamily: readerFontStack('mono'),
      fontSize: 18,
      fontWeight: 400,
      overrideBookFont: false,
      letterSpacing: 0,
      wordSpacing: 0,
      lineHeight: 1.8,
      pageWidth: 700,
      horizontalInset: 24,
      verticalInset: 0,
      paragraphSpacing: 0.8,
      firstLineIndent: 0,
      textAlign: 'left',
      cjkWrapOptimize: false,
      hideScrollbar: false,
      transparentBackground: false,
      topInset: 56,
      bottomInset: 44,
    })

    expect(css).not.toContain('font-family:')
    expect(css).not.toContain('scrollbar-width')
    expect(css).not.toContain('::-webkit-scrollbar')
  })

  it('finds text matches case-insensitively with source offsets', () => {
    const text = 'Alice 和 ALICE 都说 alice。'
    const matches = findTextMatches(text, 'alice', 10)

    expect(matches.map((match) => match.offset)).toEqual([0, 8, 17])
    expect(matches.every((match) => match.length === 5)).toBe(true)
    expect(findTextMatches(text, '', 10)).toEqual([])
    expect(findTextMatches('aaa', 'a', 2)).toEqual([
      { offset: 0, length: 1 },
      { offset: 1, length: 1 },
    ])
  })

  it('builds snippets around a match without changing the source', () => {
    const text = `${'前文'.repeat(30)}关键词${'后文'.repeat(30)}`
    const offset = text.indexOf('关键词')
    const snippet = makeSnippet(text, offset, 3, 10)

    expect(snippet.startsWith('…')).toBe(true)
    expect(snippet.endsWith('…')).toBe(true)
    expect(snippet).toContain('关键词')
  })

  it('splits chapters with built-in and custom rules', () => {
    const chapters = splitTextChaptersWithRules(
      '书名\n\n第1章 开始\n正文一\n\n序章 雨夜\n正文二\n\nChapter 3 - End\n正文三\n',
      defaultChapterRules,
    )

    expect(chapters).toEqual([
      { title: '第1章 开始', content: '正文一' },
      { title: '序章 雨夜', content: '正文二' },
      { title: 'Chapter 3 - End', content: '正文三' },
    ])

    const custom = [
      {
        id: 'custom',
        name: '方括号标题',
        pattern: '^=== (.+) ===$',
        enabled: true,
        builtIn: false,
        examples: [],
      },
    ]
    expect(splitTextChaptersWithRules('=== 第一段 ===\n内容', custom)).toEqual([
      { title: '第一段', content: '内容' },
    ])
  })

  it('previews chapter rule hits and errors', () => {
    const preview = previewChapterRule('^第(\\d+)章\\s*(.*)$', ['第1章 开始', '普通段落'])
    expect(preview.kind).toBe('items')
    if (preview.kind === 'items') {
      expect(preview.items[0]?.hit).toBe(true)
      expect(preview.items[1]?.hit).toBe(false)
    }

    expect(previewChapterRule('[', ['第1章']).kind).toBe('error')
  })

  it('matches and formats reader shortcuts', () => {
    const event = new KeyboardEvent('keydown', { key: 'b', ctrlKey: true })
    expect(matchesShortcut(event, 'Mod+B', false)).toBe(true)
    expect(matchesShortcut(event, 'Mod+B', true)).toBe(false)
    expect(matchesShortcut(new KeyboardEvent('keydown', { key: 'b' }), 'Mod+B', false)).toBe(false)
    expect(matchesShortcut(new KeyboardEvent('keydown', { key: 'ArrowRight' }), 'ArrowRight')).toBe(
      true,
    )
    expect(formatShortcut('Mod+B', false)).toBe('Ctrl+B')
    expect(formatShortcut('Mod+B', true)).toBe('⌘B')
  })

  it('detects editable targets for shortcut guards', () => {
    const input = document.createElement('input')
    const div = document.createElement('div')
    expect(isEditableTarget(input)).toBe(true)
    expect(isEditableTarget(div)).toBe(false)
  })

  it('parses epub, text and pdf locators', () => {
    expect(parseReaderLocator('{"type":"epub","cfi":"epubcfi(/6/2)"}')).toMatchObject({
      type: 'epub',
      cfi: 'epubcfi(/6/2)',
    })
    expect(parseReaderLocator('{"type":"text","chapter":2,"offset":10}')).toEqual({
      type: 'text',
      chapter: 2,
      offset: 10,
      length: undefined,
    })
    expect(parseReaderLocator('{"type":"text","chapter":2,"offset":10,"length":6}')).toMatchObject({
      type: 'text',
      chapter: 2,
      offset: 10,
      length: 6,
    })
    expect(parseReaderLocator('{"type":"pdf","page":3}')).toEqual({
      type: 'pdf',
      page: 3,
      start: undefined,
      length: undefined,
    })
    expect(parseReaderLocator('{"type":"pdf","page":3,"start":12,"length":6}')).toMatchObject({
      type: 'pdf',
      page: 3,
      start: 12,
      length: 6,
    })
    expect(parseReaderLocator('{"type":"pdf","page":0}')).toBeNull()
    expect(parseReaderLocator('not-json')).toBeNull()
  })

  it('computes pdf progress from page index', () => {
    expect(pdfProgress(1, 2)).toBe(0)
    expect(pdfProgress(2, 2)).toBe(1)
    expect(pdfProgress(3, 5)).toBeCloseTo(0.5, 6)
    expect(pdfProgress(1, 1)).toBe(1)
    expect(pdfProgress(1, 0)).toBe(0)
  })

  it('finds the active pdf outline entry for the current page', () => {
    const items = [
      { id: 'pdf-0', label: '封面', href: '1', level: 0 },
      { id: 'pdf-1', label: '第一章', href: '3', level: 0 },
      { id: 'pdf-2', label: '第一节', href: '5', level: 1 },
      { id: 'pdf-3', label: '第二章', href: '9', level: 0 },
    ]

    expect(findActivePdfTocId(items, 1)).toBe('pdf-0')
    expect(findActivePdfTocId(items, 4)).toBe('pdf-1')
    expect(findActivePdfTocId(items, 7)).toBe('pdf-2')
    expect(findActivePdfTocId(items, 12)).toBe('pdf-3')
    expect(findActivePdfTocId([], 3)).toBeNull()
  })

  it('maps pdf text offsets to text layer ranges', () => {
    const root = document.createElement('div')
    root.innerHTML = '<span>Hello </span><span>world</span><br><span>again</span>'

    expect(textContentLength(root)).toBe(16)

    const inner = rangeFromTextOffsets(root, 3, 8)
    expect(inner?.toString()).toBe('lo wo')

    const crossSpan = rangeFromTextOffsets(root, 6, 11)
    expect(crossSpan?.toString()).toBe('world')

    const word = root.querySelectorAll('span')[1]?.firstChild as Text
    expect(textOffsetAtPoint(root, word, 2)).toBe(8)
    expect(rangeFromTextOffsets(root, 4, 4)).toBeNull()
  })
})
