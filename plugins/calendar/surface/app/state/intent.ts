import type { CalendarEvent, EventPatch, RecurrenceRule, Said } from '../engine/model'
import type { Scope } from '../engine/series'

export type Intent =
  | { kind: 'create'; event: CalendarEvent }
  | { kind: 'update'; event: CalendarEvent; recurrenceId: string | null; scope: Scope; patch: EventPatch; recurrenceRules?: RecurrenceRule[]; moveTo?: string }
  | { kind: 'rsvp'; event: CalendarEvent; said: Said; recurrenceId: string | null; following: boolean }
  | { kind: 'delete'; event: CalendarEvent; recurrenceId: string | null; scope: Scope }
  | { kind: 'restore'; event: CalendarEvent; from: number }

export type ServerChange = { id: string; after: CalendarEvent | null }
export type ServerResult = { changeId: string | null; changes: readonly ServerChange[] }

export class StaleChange extends Error {
  constructor() {
    super('stale')
  }
}

export type CalendarPort = {
  apply: (intent: Intent) => Promise<ServerResult>
  undo: (changeId: string) => Promise<ServerResult>
}
