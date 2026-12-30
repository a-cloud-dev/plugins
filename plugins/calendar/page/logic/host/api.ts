import type { CalendarEvent, CalendarInfo, EventFields, EventPatch, RecurrenceRule } from '@/engine/model'
import type { Scope } from '@/engine/series'
import type { EditorDraft } from '@/state/editorDraft'
import type { ViewKind } from '@/state/range'

export type WorkSpan = { day: number; start: number; end: number }
export type HourClock = 'auto' | '12' | '24'
export type CalendarSettings = {
  weekStart: number
  showWeekends: boolean
  showWeekNumbers: boolean
  work: WorkSpan[]
  declining: { zone: string; note: string } | null
  secondZone: string | null
  clocks: string[]
  defaultReminder: number | null
  reminders: Record<string, { timed: number[]; allDay: number[] }>
  eventMinutes: number
  quickMeetings: boolean
  taskLists?: string[]
  taskByDate?: string[]
  fileFolder?: string
  hourHeight: number
  defaultView: ViewKind
  phoneView: 'day' | '3days' | 'week' | 'month' | 'agenda'
  clock: HourClock
}

export type CalendarView = CalendarInfo
export type CalendarOffer = { id: string; name: string; owner: string; color: string; isListed: boolean }
export type CalendarWatched = { added: boolean; changed: boolean; removed: boolean; answered: boolean }
export type Me = { id: string; name: string; addresses: string[]; mail: string | null; isNew: boolean }
export type DayCounts = { calendars: Record<string, Record<string, number>>; next?: string | null }
export type EventRange = { events: CalendarEvent[]; next: string | null }
export type EventChanges = { status: 'done' | 'stale'; changeId: string | null; changes: Array<{ id: string; after: CalendarEvent | null }>; notNotified: string[] }
export type FeedTrouble = 'refused' | 'silent' | 'missing' | 'unreadable' | 'large'
export type FeedRequest = { name: string; color: string; address?: string; country?: string; region?: string; school?: boolean }
export type FeedMade = { calendar: CalendarView | null; trouble: FeedTrouble | null }
export type Region = { code: string; name: string }
export type TaskDue = { at: string; timeZone: string | null }
export type Task = { calendarId: string; uid: string; title: string; text: string; due: TaskDue | null; rules: RecurrenceRule[]; doneAt: number | null; isStarred: boolean; order: number; parent: string | null; about?: { title: string; to: string } | null; etag?: string; followed?: { uid: string; etag: string }[] }
export type TaskSpot = { list: string; parent: string | null; before: string | null }
export type TaskWish = { title?: string; text?: string; due?: TaskDue | null; rules?: RecurrenceRule[]; isDone?: boolean; isStarred?: boolean }
export type Thrown = { id: number; at: string; event: CalendarEvent | null; task: Task | null }
export type TrashPage = { thrown: Thrown[]; next: number | null }
export type CreateEventRequest = { calendarId: string; fields: EventFields; recurrenceRules: RecurrenceRule[] }
export type UpdateEventRequest = { calendarId: string; uid: string; scope: Scope; recurrenceId: string | null; patch: EventPatch; recurrenceRules: RecurrenceRule[] | null; moveTo: string | null; expectedSequence: number }
export type CalendarRequest = { name: string; color: string }
export type ImportWhy = { broken: number; nameless: number; large: number; full: number; hidden: number; other: number }
export type ImportResult = { added: number; updated: number; skipped: number; why: ImportWhy }
export type FileRange = [from: number, to: number]
export type ImportPlan = { isCalendar: boolean; done: ImportResult; zones: FileRange[]; parts: FileRange[][] }
export type ExportProgress = { id: number; share: number }
export type TextPiece = { text: string; next: number | null }
export type ShareRole = 'busy' | 'view' | 'edit' | 'manage'
export type Party = { kind: 'user' | 'group'; id: string; name: string; address: string }
export type GuestParty = { kind: 'user' | 'mail' | 'group'; id: string; name: string; address: string; count?: number }
export type CalendarShare = { id: string; party: string; kind: 'user' | 'group' | 'everyone'; name: string; role: ShareRole }
export type BusyPerson = { id: string; visible: boolean; intervals: Array<{ startMs: number; endMs: number; status: 'busy' | 'tentative' }> }
export type Place = { view: ViewKind; day: number; isSideOpen: boolean }
export type Start = { me: Me; calendars: CalendarView[]; settings: CalendarSettings; path: string; place: Place | null; draft: EditorDraft | null }
