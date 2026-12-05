export type ReaderLocator =
  | {
      type: 'epub'
      cfi: string
      href?: string
    }
  | {
      type: 'text'
      chapter: number
      offset: number
    }
  | {
      type: 'pdf'
      page: number
    }

export interface ReaderLocation {
  locator: ReaderLocator
  percentage: number
}

export interface ReaderTocItem {
  id: string
  label: string
  href: string
  level: number
}

export interface ReaderAdapter {
  open(url: string, container: HTMLElement): Promise<void>
  getToc(): ReaderTocItem[]
  display(locator: ReaderLocator): Promise<void>
  displayHref(href: string): Promise<void>
  next(): Promise<void>
  prev(): Promise<void>
  currentLocation(): ReaderLocation | null
  onLocationChange(handler: (location: ReaderLocation) => void): () => void
  destroy(): void
}
