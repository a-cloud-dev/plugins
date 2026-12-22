import type { CollabParticipant, Focus } from '@/types/api'
import type { CaretBox, SelectionBox, ViewInfo } from '@/ui/editor/engine/types'
import type { RemoteMark } from '@/ui/editor/viewport/types'

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

function numbers(value: unknown, keys: readonly string[]): Record<string, number> | null {
  if (!isRecord(value)) return null
  const found: Record<string, number> = {}
  for (const key of keys) {
    const item = value[key]
    if (typeof item !== 'number') return null
    found[key] = item
  }
  return found
}

function caretOf(value: unknown): CaretBox | null {
  const box = numbers(value, ['page', 'x', 'top', 'height', 'width'])
  return box ? { page: box.page ?? 0, x: box.x ?? 0, top: box.top ?? 0, height: box.height ?? 0, width: box.width ?? 0 } : null
}

function selectionOf(value: unknown): SelectionBox[] {
  if (!Array.isArray(value)) return []
  return value.flatMap((item) => {
    const box = numbers(item, ['page', 'x', 'y', 'w', 'h'])
    return box ? [{ page: box.page ?? 0, x: box.x ?? 0, y: box.y ?? 0, w: box.w ?? 0, h: box.h ?? 0 }] : []
  })
}

export function focusOf(view: ViewInfo, typing: boolean): Focus {
  return { unit: 'page', range: { caret: view.caret, selection: view.selection.slice(0, 24) }, typing }
}

export function marksOf(roster: readonly CollabParticipant[], youConnection: string | null): RemoteMark[] {
  return roster.flatMap((participant) => {
    const focus = participant.focus
    if (participant.connection === youConnection || !focus || focus.unit !== 'page' || !isRecord(focus.range)) return []
    return [{ connection: participant.connection, name: participant.name, color: participant.color, caret: caretOf(focus.range.caret), selection: selectionOf(focus.range.selection) }]
  })
}
