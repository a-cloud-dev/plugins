import type { CalendarInfo } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { homeFor, type EditorDraft } from './editorDraft'

export function rescuedDraft(draft: EditorDraft, editing: Occurrence | undefined, calendars: readonly CalendarInfo[]): EditorDraft | null {
  if (draft.occurrenceId === null) return null
  const home = calendars.find((calendar) => calendar.id === editing?.calendarId)
  if (home?.rights.mayWriteAll) return null
  return { ...draft, occurrenceId: null, calendarId: homeFor(calendars, draft.calendarId) }
}
