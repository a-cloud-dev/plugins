import type { BusyInterval } from '../engine/model'
import { MS_MINUTE, zoneTable } from '../engine/time'
import { intervalFromDraft, isBackwards, type EditorDraft } from './editorDraft'

export type Slot = { fromMs: number; toMs: number }
export type GuestTime = 'free' | 'maybe' | 'busy' | 'unknown'

export function slotOf(draft: EditorDraft, displayZone: string): Slot | null {
  if (draft.allDay || isBackwards(draft)) return null
  const { start, end } = intervalFromDraft(draft)
  const table = zoneTable(draft.zone ?? displayZone)
  return { fromMs: table.localToInstant(start * MS_MINUTE), toMs: table.localToInstant(end * MS_MINUTE) }
}

export function guestTime(spans: readonly BusyInterval[] | undefined, slot: Slot, own: Slot | null): GuestTime | null {
  if (!spans) return 'unknown'
  const meets = spans.filter(({ start, end }) => start < slot.toMs && end > slot.fromMs)
  const others = meets.filter(({ start, end }) => start !== own?.fromMs || end !== own.toMs)
  if (others.some(({ status }) => status !== 'tentative')) return 'busy'
  if (others.length > 0) return 'maybe'
  return meets.length > 0 ? null : 'free'
}
