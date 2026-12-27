import type { CalendarEvent, CalendarInfo } from '../engine/model'
import { invert, type EntityChange } from '../engine/series'
import { StaleChange, type CalendarPort, type Intent, type ServerResult } from './intent'

export type { CalendarPort } from './intent'

export type EventMap = ReadonlyMap<string, CalendarEvent>

export type HistoryEntry = { key: number; label: string; changes: EntityChange[]; changeId: string | null; undoneAs: string | null; said?: string }

export type FailureKind = 'failed' | 'stale' | 'changed'

export type StoreState = {
  events: EventMap
  calendars: readonly CalendarInfo[]
  undoStack: readonly HistoryEntry[]
  redoStack: readonly HistoryEntry[]
  pending: number
  failure: FailureKind | null
  lastAction: { kind: 'commit' | 'undo' | 'redo'; label: string; changes: readonly EntityChange[]; said?: string } | null
}

const HISTORY_LIMIT = 100

export function applyChanges(events: EventMap, changes: readonly EntityChange[]): EventMap {
  const next = new Map(events)
  for (const change of changes) {
    if (change.after) next.set(change.id, change.after)
    else next.delete(change.id)
  }
  return next
}

export function applyServer(events: EventMap, result: ServerResult): EventMap {
  const next = new Map(events)
  for (const change of result.changes) {
    if (change.after) next.set(change.id, change.after)
    else next.delete(change.id)
  }
  return next
}

function failureOf(error: unknown, whenStale: FailureKind): FailureKind {
  return error instanceof StaleChange ? whenStale : 'failed'
}

export class CalendarStore {
  private made = 0
  private moment = 0
  private readonly changedAt = new Map<string, number>()
  private readonly underway = new Set<HistoryEntry>()
  private readonly uids = new Map<string, string>()
  private readonly ids = new Map<string, string>()
  private state: StoreState
  private readonly listeners = new Set<() => void>()
  private readonly port: CalendarPort
  private queue: Promise<void> = Promise.resolve()

  constructor(events: readonly CalendarEvent[], calendars: readonly CalendarInfo[], port: CalendarPort) {
    this.state = {
      events: new Map(events.map((event) => [event.id, event])),
      calendars,
      undoStack: [],
      redoStack: [],
      pending: 0,
      failure: null,
      lastAction: null,
    }
    this.port = port
  }

  getState = (): StoreState => this.state

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener)
    return () => this.listeners.delete(listener)
  }

  private set(next: Partial<StoreState>): void {
    this.state = { ...this.state, ...next }
    this.listeners.forEach((listener) => listener())
  }

  setCalendarVisible(id: string, isVisible: boolean): void {
    this.set({ calendars: this.state.calendars.map((calendar) => (calendar.id === id ? { ...calendar, isVisible } : calendar)) })
  }

  setCalendars(calendars: readonly CalendarInfo[]): void {
    this.set({ calendars })
  }

  clearFailure(): void {
    this.set({ failure: null })
  }

  now(): number {
    return this.moment
  }

  private changed(ids: readonly { id: string }[]): void {
    this.moment += 1
    for (const { id } of ids) this.changedAt.set(id, this.moment)
  }

  private isNewer(id: string, since: number): boolean {
    return (this.changedAt.get(id) ?? 0) > since || [...this.underway].some(({ changes }) => changes.some((change) => change.id === id))
  }

  mergeEvents(events: readonly CalendarEvent[], since: number): void {
    const next = new Map(this.state.events)
    for (const event of events) if (!this.isNewer(event.id, since)) next.set(event.id, event)
    this.set({ events: next })
  }

  async refresh(load: () => Promise<readonly CalendarEvent[]>): Promise<boolean> {
    await this.queue
    const since = this.now()
    const loaded = await load()
    if (this.state.pending > 0) return false
    const own = [...this.state.events.values()].filter(({ id }) => this.isNewer(id, since))
    const events = [...loaded.filter(({ id }) => !this.isNewer(id, since)), ...own]
    this.set({ events: new Map(events.map((event) => [event.id, event])) })
    return true
  }

  forget(): void {
    this.set({ events: new Map() })
  }

  dropCalendar(calendarId: string): void {
    this.set({ events: new Map([...this.state.events].filter(([, event]) => event.calendarId !== calendarId)) })
  }

  commit(label: string, changes: readonly EntityChange[], intent: Intent, said?: string): void {
    if (changes.length === 0) return
    const entry: HistoryEntry = { key: (this.made += 1), label, changes: [...changes], changeId: null, undoneAs: null, said }
    this.set({
      events: applyChanges(this.state.events, changes),
      undoStack: [...this.state.undoStack, entry].slice(-HISTORY_LIMIT),
      redoStack: [],
      lastAction: { kind: 'commit', label, changes, said },
    })
    this.enqueue(
      entry,
      () => this.port.apply({ ...intent, event: this.eventNow(intent.event) }),
      (result) => this.adoptCommit(entry, result),
      () => this.rollback(entry),
      'changed',
    )
  }

  undo(): void {
    const entry = this.state.undoStack[this.state.undoStack.length - 1]
    if (!entry) return
    this.set({
      events: applyChanges(this.state.events, invert(entry.changes)),
      undoStack: this.state.undoStack.slice(0, -1),
      redoStack: [...this.state.redoStack, entry],
      lastAction: { kind: 'undo', label: entry.label, changes: [], said: entry.said },
    })
    this.enqueue(
      entry,
      () => this.callUndo(this.entryNow(entry).changeId),
      (result) => this.adoptUndo(entry, result),
      (error) => this.restoreAfterFailedUndo(entry, error),
    )
  }

  redo(): void {
    const entry = this.state.redoStack[this.state.redoStack.length - 1]
    if (!entry) return
    this.set({
      events: applyChanges(this.state.events, entry.changes),
      redoStack: this.state.redoStack.slice(0, -1),
      undoStack: [...this.state.undoStack, entry],
      lastAction: { kind: 'redo', label: entry.label, changes: entry.changes, said: entry.said },
    })
    this.enqueue(
      entry,
      () => this.callUndo(this.entryNow(entry).undoneAs),
      (result) => this.adoptRedo(entry, result),
      (error) => this.restoreAfterFailedRedo(entry, error),
    )
  }

  private callUndo(changeId: string | null): Promise<ServerResult> {
    return changeId === null ? Promise.reject(new StaleChange()) : this.port.undo(changeId)
  }

  private entryNow(entry: HistoryEntry): HistoryEntry {
    return [...this.state.undoStack, ...this.state.redoStack].find(({ key }) => key === entry.key) ?? entry
  }

  private replaceEntry(entry: HistoryEntry, next: Partial<HistoryEntry>): void {
    const swap = (stack: readonly HistoryEntry[]) => stack.map((candidate) => (candidate.key === entry.key ? { ...candidate, ...next } : candidate))
    this.set({ undoStack: swap(this.state.undoStack), redoStack: swap(this.state.redoStack) })
  }

  private eventNow(event: CalendarEvent): CalendarEvent {
    const kept = this.uids.get(event.uid)
    return kept === undefined ? event : { ...event, uid: kept }
  }

  uidNow(uid: string): string {
    return this.uids.get(uid) ?? uid
  }

  idNow = (id: string): string => {
    const kept = this.ids.get(id)
    return kept === undefined ? id : this.idNow(kept)
  }

  private adoptCommit(entry: HistoryEntry, result: ServerResult): void {
    const made = entry.changes.find(({ before }) => before === null)?.after
    const kept = result.changes.find(({ after }) => after)?.after
    const isOneNew = made !== undefined && made !== null && kept !== undefined && kept !== null && entry.changes.length === 1
    if (isOneNew) this.uids.set(made.uid, kept.uid)
    const [shown] = entry.changes.map(({ after }) => after)
    if (entry.changes.length === 1 && shown && kept && shown.id !== kept.id) this.ids.set(shown.id, kept.id)
    this.set({ events: applyServer(this.state.events, result) })
    this.replaceEntry(entry, { changeId: result.changeId, ...(isOneNew ? { changes: [{ id: kept.id, before: null, after: kept }] } : {}) })
  }

  private adoptUndo(entry: HistoryEntry, result: ServerResult): void {
    this.set({ events: applyServer(this.state.events, result) })
    this.replaceEntry(entry, { undoneAs: result.changeId })
  }

  private adoptRedo(entry: HistoryEntry, result: ServerResult): void {
    this.set({ events: applyServer(this.state.events, result) })
    this.replaceEntry(entry, { changeId: result.changeId })
  }

  private rollback(entry: HistoryEntry): void {
    this.set({
      events: applyChanges(this.state.events, invert(entry.changes)),
      undoStack: this.state.undoStack.filter((candidate) => candidate.key !== entry.key),
    })
  }

  private restoreAfterFailedUndo(entry: HistoryEntry, error: unknown): void {
    const stale = error instanceof StaleChange
    this.set({
      events: applyChanges(this.state.events, this.entryNow(entry).changes),
      redoStack: this.state.redoStack.filter((candidate) => candidate.key !== entry.key),
      undoStack: stale ? this.state.undoStack : [...this.state.undoStack, this.entryNow(entry)],
    })
  }

  private restoreAfterFailedRedo(entry: HistoryEntry, error: unknown): void {
    const stale = error instanceof StaleChange
    this.set({
      events: applyChanges(this.state.events, invert(this.entryNow(entry).changes)),
      undoStack: this.state.undoStack.filter((candidate) => candidate.key !== entry.key),
      redoStack: stale ? this.state.redoStack : [...this.state.redoStack, this.entryNow(entry)],
    })
  }

  private enqueue(entry: HistoryEntry, run: () => Promise<ServerResult>, onDone: (result: ServerResult) => void, onFailure: (error: unknown) => void, whenStale: FailureKind = 'stale'): void {
    const own = { ...entry }
    this.underway.add(own)
    this.set({ pending: this.state.pending + 1 })
    const settle = (ids: readonly { id: string }[]) => {
      this.underway.delete(own)
      this.changed([...entry.changes, ...ids])
    }
    this.queue = this.queue.then(() =>
      run().then(
        (result) => {
          onDone(result)
          settle(result.changes)
          this.set({ pending: this.state.pending - 1 })
        },
        (error: unknown) => {
          onFailure(error)
          settle([])
          this.set({ pending: this.state.pending - 1, failure: failureOf(error, whenStale) })
        },
      ),
    )
  }
}
