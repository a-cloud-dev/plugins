type Json = Record<string, unknown>
type Event = Json & { id: string; uid: string; calendarId: string; sequence: number; recurrenceOverrides: Record<string, Json>; recurrenceRules: unknown[]; start: string }
type Logged = { id: string; before: Event | null; after: Event | null }

const calendars = [
  { id: 'cal-1', name: 'Persönlich', color: '#1a73e8', kind: 'personal', rights: { mayReadFreeBusy: true, mayReadItems: true, mayWriteAll: true, mayWriteOwn: true, mayUpdatePrivate: true, mayRSVP: true, mayAdmin: true, mayDelete: true }, owner: null, timeZone: null },
]

const DEFAULTS = { description: '', location: '', timeZone: null, duration: 'PT1H', showWithoutTime: false, status: 'confirmed', freeBusyStatus: 'busy', privacy: 'public', color: null, participants: {}, links: {}, alerts: [], kind: 'event', bufferBefore: 0, bufferAfter: 0 }

function day(offset: number, time: string): string {
  const date = new Date(Date.now() + offset * 86_400_000)
  return `${date.toISOString().slice(0, 10)}T${time}`
}

export type CalendarMock = { events: Map<string, Event>; log: Map<string, Logged[]>; counter: number }

export function createCalendarMock(): CalendarMock {
  const seed: Event[] = [
    { ...DEFAULTS, id: 'ev-1', uid: 'ev-1@a.cloud', calendarId: 'cal-1', title: 'Standup', start: day(0, '09:30:00'), duration: 'PT30M', timeZone: 'Europe/Berlin', recurrenceRules: [{ frequency: 'daily', count: 30 }], excludedRecurrenceRules: [], recurrenceOverrides: {}, sequence: 0, updated: new Date().toISOString() },
    { ...DEFAULTS, id: 'ev-2', uid: 'ev-2@a.cloud', calendarId: 'cal-1', title: 'Kundentermin', start: day(1, '14:00:00'), duration: 'PT1H', timeZone: 'Europe/Berlin', recurrenceRules: [], excludedRecurrenceRules: [], recurrenceOverrides: {}, sequence: 0, updated: new Date().toISOString() },
  ]
  return { events: new Map(seed.map((event) => [event.id, event])), log: new Map(), counter: 0 }
}

function record(mock: CalendarMock, changes: Logged[]): { changes: Array<{ id: string; after: Event | null }>; changeId: string } {
  mock.counter += 1
  const changeId = `chg-${mock.counter}`
  mock.log.set(changeId, changes)
  for (const change of changes) {
    if (change.after) mock.events.set(change.id, change.after)
    else mock.events.delete(change.id)
  }
  return { changes: changes.map((change) => ({ id: change.id, after: change.after })), changeId }
}

function bump(event: Event, extra: Json): Event {
  return { ...event, ...extra, sequence: event.sequence + 1, updated: new Date().toISOString() }
}

function record_(value: unknown): Json {
  return typeof value === 'object' && value !== null && !Array.isArray(value) ? Object.fromEntries(Object.entries(value)) : {}
}

function list(value: unknown): unknown[] {
  return Array.isArray(value) ? value : []
}

export type CalendarReply = { status: number; body: unknown } | null

export function calendarApi(mock: CalendarMock, method: string, path: string, query: URLSearchParams, body: Json): CalendarReply {
  if (path === '/calendar/calendars' && method === 'GET') return { status: 200, body: calendars }
  if (path === '/calendar/events' && method === 'GET') return { status: 200, body: { fromMs: Number(query.get('from')), toMs: Number(query.get('to')), events: [...mock.events.values()], occurrences: [], isTruncated: false } }
  if (path === '/calendar/events' && method === 'POST') {
    mock.counter += 1
    const id = `ev-n${mock.counter}`
    const fields = record_(body.fields)
    const event: Event = { ...DEFAULTS, ...fields, id, uid: `${id}@a.cloud`, calendarId: String(body.calendarId), recurrenceRules: list(body.recurrenceRules), excludedRecurrenceRules: [], recurrenceOverrides: {}, sequence: 0, updated: new Date().toISOString(), start: String(fields.start) }
    return { status: 201, body: { ...event, ...record(mock, [{ id, before: null, after: event }]) } }
  }
  if (/^\/calendar\/calendars\/[^/]+\/events\/[^/]+\/rsvp$/.test(path) && method === 'POST') return { status: 200, body: null }
  const one = path.match(/^\/calendar\/calendars\/([^/]+)\/events\/([^/]+)$/)
  if (one) {
    const uid = decodeURIComponent(one[2] ?? '')
    const current = [...mock.events.values()].find((event) => event.uid === uid)
    if (!current) return { status: 404, body: { code: 'not_found', message: 'Not found', field: null } }
    if (method === 'PUT') {
      if (Number(body.expectedSequence) !== current.sequence) return { status: 409, body: { code: 'stale_sequence', message: 'Changed meanwhile', field: null } }
      const patch = record_(body.patch)
      const recurrenceId = typeof body.recurrenceId === 'string' ? body.recurrenceId : null
      const after = body.scope === 'this' && recurrenceId ? bump(current, { recurrenceOverrides: { ...current.recurrenceOverrides, [recurrenceId]: { ...(current.recurrenceOverrides[recurrenceId] ?? {}), ...patch } } }) : bump(current, { ...patch, ...(body.recurrenceRules ? { recurrenceRules: body.recurrenceRules } : {}) })
      return { status: 200, body: record(mock, [{ id: current.id, before: current, after }]) }
    }
    if (method === 'DELETE') {
      const recurrenceId = query.get('recurrenceId')
      const after = query.get('scope') === 'this' && recurrenceId ? bump(current, { recurrenceOverrides: { ...current.recurrenceOverrides, [recurrenceId]: { excluded: true } } }) : null
      return { status: 200, body: record(mock, [{ id: current.id, before: current, after }]) }
    }
  }
  const undo = path.match(/^\/calendar\/changes\/([^/]+)\/undo$/)
  if (undo && method === 'POST') {
    const original = mock.log.get(decodeURIComponent(undo[1] ?? ''))
    if (!original) return { status: 404, body: { code: 'not_found', message: 'Not found', field: null } }
    const stale = original.some((change) => (mock.events.get(change.id)?.sequence ?? -1) !== (change.after?.sequence ?? -1))
    if (stale) return { status: 409, body: { code: 'changed_meanwhile', message: 'Changed meanwhile', field: null } }
    return { status: 200, body: record(mock, [...original].reverse().map((change) => ({ id: change.id, before: change.after, after: change.before }))) }
  }
  return null
}

export function calendarPage(): { component: string; props: Json } {
  return { component: 'calendar/Calendar', props: { calendars } }
}
