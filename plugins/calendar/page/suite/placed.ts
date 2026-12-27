import { draftFromInterval, type EditorDraft } from '@/app/state/editorDraft'
import { intervalOfSpan } from '@/ui/schedule/items'
import type { ScheduleSpan } from '@/ui/schedule/types'

export function placedAt(draft: EditorDraft, span: ScheduleSpan, displayZone: string): EditorDraft {
  const { allDay, startDate, startTime, endDate, endTime } = draftFromInterval(intervalOfSpan(span, draft.zone ?? displayZone), '', '')
  return { ...draft, allDay, startDate, endDate, ...(allDay ? {} : { startTime, endTime, endZone: null }) }
}
