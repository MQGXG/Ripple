import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  HighlightAnnotationSchema,
  HighlightListSchema,
  HighlightSchema,
} from '@/services/ipc/schemas'
import type { Highlight, HighlightAnnotation } from '@/types/app'

export async function listHighlights(bookId: string): Promise<Highlight[]> {
  const raw = await invokeCommand<unknown>(Commands.highlightsList, { bookId })
  return HighlightListSchema.parse(raw)
}

export async function createHighlight(
  bookId: string,
  locatorJson: string,
  selectedText: string,
  color: string,
): Promise<Highlight> {
  const raw = await invokeCommand<unknown>(Commands.highlightsCreate, {
    input: { bookId, locatorJson, selectedText, color },
  })

  return HighlightSchema.parse(raw)
}

export async function updateHighlightColor(
  bookId: string,
  highlightId: string,
  color: string,
): Promise<Highlight> {
  const raw = await invokeCommand<unknown>(Commands.highlightsUpdate, {
    input: { bookId, highlightId, color },
  })

  return HighlightSchema.parse(raw)
}

export async function deleteHighlight(bookId: string, highlightId: string): Promise<void> {
  await invokeCommand<void>(Commands.highlightsDelete, { bookId, highlightId })
}

export async function createAnnotation(
  bookId: string,
  highlightId: string,
  content: string,
): Promise<HighlightAnnotation> {
  const raw = await invokeCommand<unknown>(Commands.annotationsCreate, {
    input: { bookId, highlightId, content },
  })

  return HighlightAnnotationSchema.parse(raw)
}

export async function updateAnnotation(
  bookId: string,
  annotationId: string,
  content: string,
): Promise<HighlightAnnotation> {
  const raw = await invokeCommand<unknown>(Commands.annotationsUpdate, {
    input: { bookId, annotationId, content },
  })

  return HighlightAnnotationSchema.parse(raw)
}

export async function deleteAnnotation(bookId: string, annotationId: string): Promise<void> {
  await invokeCommand<void>(Commands.annotationsDelete, { bookId, annotationId })
}
