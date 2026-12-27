import { describe, expect, test } from 'vitest'
import fc from 'fast-check'
import { makeEvent } from '../engine/build'
import { expandEvent } from '../engine/expand'
import { FULL_RIGHTS, type CalendarEvent, type CalendarInfo } from '../engine/model'
import { deleteOccurrence, editOccurrence } from '../engine/series'
import { formatLocal, parseLocal, zoneTable } from '../engine/time'
import { StaleChange, type CalendarPort, type Intent, type ServerResult } from './intent'
import { CalendarStore } from './store'

const calendars: CalendarInfo[] = [
  { id: 'work', name: 'Arbeit', color: '#1a73e8', kind: 'personal', rights: FULL_RIGHTS, isVisible: true, owner: null, leavable: false, timeZone: null },
]
const ctx = { displayZone: 'Europe/Berlin', myAddresses: [''] }

function weekly(): CalendarEvent {
  return makeEvent('w', {
    start: '2026-12-01T10:00:00',
    timeZone: 'Europe/Berlin',
    duration: 'PT30M',
    title: 'Standup',
    recurrenceRules: [{ frequency: 'weekly', byDay: [{ day: 'tu' }] }],
  })
}

function starts(events: CalendarEvent[], from: string, to: string): string[] {
  const table = zoneTable('Europe/Berlin')
  const out: string[] = []
  for (const event of events) {
    for (const occurrence of expandEvent(event, table.localToInstant(parseLocal(`${from}T00:00:00`)), table.localToInstant(parseLocal(`${to}T00:00:00`)), ctx)) {
      out.push(`${formatLocal(table.instantToLocal(occurrence.startMs))} ${occurrence.title}`)
    }
  }
  return out.sort()
}

describe('series scopes', () => {
  const counter = () => {
    let n = 0
    return () => `new${(n += 1)}`
  }

  test('this: only one occurrence moves', () => {
    const event = weekly()
    const changes = editOccurrence(event, '2026-12-08T10:00:00', { start: '2026-12-09T14:00:00' }, 'this', counter())
    const after = changes.flatMap((c) => (c.after ? [c.after] : []))
    expect(starts(after, '2026-12-01', '2026-12-23')).toEqual(['2026-12-01T10:00:00 Standup', '2026-12-09T14:00:00 Standup', '2026-12-15T10:00:00 Standup', '2026-12-22T10:00:00 Standup'])
  })

  test('all: the whole series moves and the weekday follows', () => {
    const changes = editOccurrence(weekly(), '2026-12-08T10:00:00', { start: '2026-12-09T14:00:00' }, 'all', counter())
    const after = changes.flatMap((c) => (c.after ? [c.after] : []))
    expect(starts(after, '2026-12-01', '2026-12-23')).toEqual(['2026-12-02T14:00:00 Standup', '2026-12-09T14:00:00 Standup', '2026-12-16T14:00:00 Standup'])
  })

  test('following: the past stays, the future changes', () => {
    const changes = editOccurrence(weekly(), '2026-12-15T10:00:00', { start: '2026-12-15T16:00:00', title: 'Standup neu' }, 'following', counter())
    expect(changes).toHaveLength(2)
    const after = changes.flatMap((c) => (c.after ? [c.after] : []))
    expect(starts(after, '2026-12-01', '2026-12-30')).toEqual([
      '2026-12-01T10:00:00 Standup',
      '2026-12-08T10:00:00 Standup',
      '2026-12-15T16:00:00 Standup neu',
      '2026-12-22T16:00:00 Standup neu',
      '2026-12-29T16:00:00 Standup neu',
    ])
  })

  test('delete this, following and all', () => {
    const event = weekly()
    const check = (scope: 'this' | 'following' | 'all', expected: string[]) => {
      const after = deleteOccurrence(event, '2026-12-15T10:00:00', scope).flatMap((c) => (c.after ? [c.after] : []))
      expect(starts(after, '2026-12-01', '2026-12-30')).toEqual(expected)
    }
    check('this', ['2026-12-01T10:00:00 Standup', '2026-12-08T10:00:00 Standup', '2026-12-22T10:00:00 Standup', '2026-12-29T10:00:00 Standup'])
    check('following', ['2026-12-01T10:00:00 Standup', '2026-12-08T10:00:00 Standup'])
    check('all', [])
  })

  test('following with a count keeps the total number of occurrences', () => {
    const event = { ...weekly(), recurrenceRules: [{ frequency: 'weekly' as const, byDay: [{ day: 'tu' as const }], count: 6 }] }
    const changes = editOccurrence(event, '2026-12-15T10:00:00', { start: '2026-12-15T11:00:00' }, 'following', counter())
    const after = changes.flatMap((c) => (c.after ? [c.after] : []))
    expect(starts(after, '2026-12-01', '2027-03-01')).toHaveLength(6)
  })
})

function resultOf(changes: ReadonlyArray<{ id: string; after: CalendarEvent | null }>, changeId: string): ServerResult {
  return { changeId, changes }
}

function memoryPort(initial: readonly CalendarEvent[]): CalendarPort & { stale: Set<string> } {
  let events = new Map(initial.map((event) => [event.id, event]))
  const log = new Map<string, Array<{ id: string; before: CalendarEvent | null; after: CalendarEvent | null }>>()
  let n = 0
  let ids = 0
  const stale = new Set<string>()
  const run = (changes: Array<{ id: string; before: CalendarEvent | null; after: CalendarEvent | null }>): ServerResult => {
    for (const change of changes) {
      if (change.after) events = new Map(events).set(change.id, change.after)
      else {
        events = new Map(events)
        events.delete(change.id)
      }
    }
    n += 1
    const id = `c${n}`
    log.set(id, changes)
    return resultOf(changes.map((change) => ({ id: change.id, after: change.after })), id)
  }
  const changesFor = (intent: Intent) => {
    if (intent.kind === 'create' || intent.kind === 'restore') return [{ id: intent.event.id, before: null, after: intent.event }]
    const current = events.get(intent.event.id) ?? intent.event
    if (intent.kind === 'rsvp') return []
    if (intent.kind === 'delete') return deleteOccurrence(current, intent.recurrenceId, intent.scope)
    return editOccurrence(current, intent.recurrenceId, intent.patch, intent.scope, () => `s${(ids += 1)}`)
  }
  return {
    stale,
    apply: (intent) => Promise.resolve(run(changesFor(intent))),
    undo: (changeId) => {
      const original = log.get(changeId)
      if (!original || stale.has(changeId)) return Promise.reject(new StaleChange())
      return Promise.resolve(run([...original].reverse().map((change) => ({ id: change.id, before: change.after, after: change.before }))))
    },
  }
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 0))

describe('store', () => {
  const base = [weekly(), makeEvent('single', { start: '2026-12-15T09:00:00', timeZone: 'Europe/Berlin', title: 'Einzel' })]

  test('commit, undo and redo converge on what the server holds', async () => {
    await fc.assert(
      fc.asyncProperty(fc.array(fc.record({ target: fc.constantFrom('w', 'single'), minutes: fc.integer({ min: 0, max: 1380 }), scope: fc.constantFrom('this', 'all', 'following') }), { minLength: 1, maxLength: 8 }), async (moves) => {
        let n = 0
        const store = new CalendarStore(base, calendars, memoryPort(base))
        const original = new Map(store.getState().events)
        moves.forEach((move, index) => {
          const event = store.getState().events.get(move.target)
          if (!event) return
          const recurrenceId = move.target === 'w' ? '2026-12-15T10:00:00' : null
          const start = `2026-12-1${(index % 5) + 5}T${String(Math.floor(move.minutes / 60)).padStart(2, '0')}:${String(move.minutes % 60).padStart(2, '0')}:00`
          const patch = { start }
          store.commit('Verschoben', editOccurrence(event, recurrenceId, patch, move.scope, () => `n${(n += 1)}`), { kind: 'update', event, recurrenceId, scope: move.scope, patch })
        })
        await settle()
        const final = new Map(store.getState().events)
        const steps = store.getState().undoStack.length
        for (let i = 0; i < steps; i += 1) store.undo()
        await settle()
        expect([...store.getState().events.values()].map((event) => event.start).sort()).toEqual([...original.values()].map((event) => event.start).sort())
        for (let i = 0; i < steps; i += 1) store.redo()
        await settle()
        expect([...store.getState().events.values()].map((event) => event.start).sort()).toEqual([...final.values()].map((event) => event.start).sort())
      }),
      { numRuns: 40 },
    )
  })

  test('the screen shows the local result first and then the server result', async () => {
    const store = new CalendarStore(base, calendars, memoryPort(base))
    const event = store.getState().events.get('single')
    if (!event) throw new Error('missing')
    const patch = { start: '2026-12-16T09:00:00' }
    store.commit('Verschoben', editOccurrence(event, null, patch, 'all', () => 'x'), { kind: 'update', event, recurrenceId: null, scope: 'all', patch })
    expect(store.getState().events.get('single')?.start).toBe('2026-12-16T09:00:00')
    expect(store.getState().undoStack[0]?.changeId).toBeNull()
    await settle()
    expect(store.getState().undoStack[0]?.changeId).toBe('c1')
  })

  test('a failing save rolls the change back and reports', async () => {
    const failing: CalendarPort = { apply: () => Promise.reject(new Error('offline')), undo: () => Promise.reject(new Error('offline')) }
    const store = new CalendarStore(base, calendars, failing)
    const event = store.getState().events.get('single')
    if (!event) throw new Error('missing')
    const patch = { start: '2026-12-16T09:00:00' }
    store.commit('Verschoben', editOccurrence(event, null, patch, 'all', () => 'x'), { kind: 'update', event, recurrenceId: null, scope: 'all', patch })
    expect(store.getState().events.get('single')?.start).toBe('2026-12-16T09:00:00')
    await settle()
    expect(store.getState().events.get('single')).toBe(event)
    expect(store.getState().failure).toBe('failed')
    expect(store.getState().undoStack).toHaveLength(0)
    expect(store.getState().pending).toBe(0)
  })

  test('a change refused because somebody else changed the event is taken back and does not speak of an undo', async () => {
    const refusing: CalendarPort = { apply: () => Promise.reject(new StaleChange()), undo: () => Promise.reject(new StaleChange()) }
    const store = new CalendarStore(base, calendars, refusing)
    const event = store.getState().events.get('single')
    if (!event) throw new Error('missing')
    const patch = { title: 'Mine' }
    store.commit('edited', editOccurrence(event, null, patch, 'all', () => 'x'), { kind: 'update', event, recurrenceId: null, scope: 'all', patch })
    await settle()
    expect(store.getState().events.get('single')).toBe(event)
    expect(store.getState().failure).toBe('changed')
  })

  test('an undo refused because somebody else changed the event leaves the stack and says so', async () => {
    const port = memoryPort(base)
    const store = new CalendarStore(base, calendars, port)
    const event = store.getState().events.get('single')
    if (!event) throw new Error('missing')
    const patch = { start: '2026-12-16T09:00:00' }
    store.commit('Verschoben', editOccurrence(event, null, patch, 'all', () => 'x'), { kind: 'update', event, recurrenceId: null, scope: 'all', patch })
    await settle()
    port.stale.add('c1')
    store.undo()
    await settle()
    expect(store.getState().failure).toBe('stale')
    expect(store.getState().undoStack).toHaveLength(0)
    expect(store.getState().redoStack).toHaveLength(0)
    expect(store.getState().events.get('single')?.start).toBe('2026-12-16T09:00:00')
  })

  test('redo calls undo on the id of the undo', async () => {
    const calls: string[] = []
    const inner = memoryPort(base)
    const store = new CalendarStore(base, calendars, { apply: inner.apply, undo: (id) => (calls.push(id), inner.undo(id)) })
    const event = store.getState().events.get('single')
    if (!event) throw new Error('missing')
    const patch = { start: '2026-12-16T09:00:00' }
    store.commit('a', editOccurrence(event, null, patch, 'all', () => 'x'), { kind: 'update', event, recurrenceId: null, scope: 'all', patch })
    await settle()
    store.undo()
    await settle()
    store.redo()
    await settle()
    expect(calls).toEqual(['c1', 'c2'])
    expect(store.getState().events.get('single')?.start).toBe('2026-12-16T09:00:00')
  })

  test('a new commit clears the redo stack', async () => {
    const store = new CalendarStore(base, calendars, memoryPort(base))
    const event = store.getState().events.get('single')
    if (!event) throw new Error('missing')
    const patch = { start: '2026-12-16T09:00:00' }
    store.commit('a', editOccurrence(event, null, patch, 'all', () => 'x'), { kind: 'update', event, recurrenceId: null, scope: 'all', patch })
    store.undo()
    expect(store.getState().redoStack).toHaveLength(1)
    const retitle = { title: 'x' }
    store.commit('b', editOccurrence(event, null, retitle, 'all', () => 'x'), { kind: 'update', event, recurrenceId: null, scope: 'all', patch: retitle })
    expect(store.getState().redoStack).toHaveLength(0)
    await settle()
  })

  describe('a new event gets its name from the server', () => {
    const draft = makeEvent('draft', { uid: 'mine', start: '2026-12-15T12:00:00', timeZone: 'Europe/Berlin', title: 'New' })
    const kept: CalendarEvent = { ...draft, id: 'work/theirs', uid: 'theirs' }
    const started = () => {
      const told: Intent[] = []
      const undone: string[] = []
      const store = new CalendarStore([], calendars, {
        apply: async (intent) => {
          told.push(intent)
          return intent.kind === 'create' ? { changeId: 'made', changes: [{ id: draft.id, after: null }, { id: kept.id, after: kept }] } : { changeId: 'moved', changes: [{ id: kept.id, after: { ...kept, start: '2026-12-15T13:00:00' } }] }
        },
        undo: async (id) => {
          undone.push(id)
          return { changeId: `${id}-back`, changes: [{ id: kept.id, after: id === 'made' ? null : kept }] }
        },
      })
      store.commit('created', [{ id: draft.id, before: null, after: draft }], { kind: 'create', event: draft })
      return { store, told, undone, shown: () => [...store.getState().events.keys()] }
    }

    test('undone and brought back it is there once, under that name', async () => {
      const { store, shown } = started()
      await settle()
      store.undo()
      await settle()
      expect(shown()).toEqual([])
      store.redo()
      expect(shown()).toEqual([kept.id])
      await settle()
      expect(shown()).toEqual([kept.id])
    })

    test('undone before the server answered it goes away', async () => {
      const { store, undone, shown } = started()
      store.undo()
      await settle()
      expect(undone).toEqual(['made'])
      expect(store.getState().failure).toBeNull()
      expect(shown()).toEqual([])
    })

    test('moved before the server answered the change is sent with that name', async () => {
      const { store, told, shown } = started()
      const patch = { start: '2026-12-15T13:00:00' }
      store.commit('moved', editOccurrence(draft, null, patch, 'all', () => 'x'), { kind: 'update', event: draft, recurrenceId: null, scope: 'all', patch })
      await settle()
      expect(told[1]?.event.uid).toBe('theirs')
      expect(shown()).toEqual([kept.id])
    })
  })
})
