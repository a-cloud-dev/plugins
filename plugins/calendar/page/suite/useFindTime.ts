import { people } from '@/state/groups'
import { useEffect, useState, type ComponentProps } from '@a-cloud/ui'
import { hueOf, loadBusy, type Meeting, type Span } from '@/data/people'
import { useUsers } from '@/data/useUsers'
import type { Suggestion } from '@/engine/availability'
import { indexFor, occurrencesBetween } from '@/engine/index'
import { isMe } from '@/engine/identity'
import type { Person } from '@/engine/model'
import { MS_DAY, MS_MINUTE, zoneTable } from '@/engine/time'
import type { Guest } from '@/state/editorDraft'
import { useStoreState, type CalendarEnv } from '@/state/env'
import type { GuestTime } from '@/state/guestTimes'
import { isMailAddress } from '@/state/named'
import { workingHoursOf } from '@/state/work'
import { myBusy } from '@/views/myBusy'
import type { Interval } from '@/schedule/types'
import type { Signal } from '@/theme/signal'
import { FIND_WINDOW_MS, laneOf, personSignals, suggestionsFor, timesOf, type Busy, type FormEvent } from './findTime.ts'
import { spanOf, type Model } from './useModel.ts'
import type { Range } from './views.ts'

type Lanes = NonNullable<ComponentProps<'Calendar'>['lanes']>
type Wish = { guests: readonly Guest[]; minutes: number; isLate: boolean }
type Params = { env: CalendarEnv; model: Model; range: Range; isOpen: boolean; event: FormEvent | null; onDay: (day: number) => void }

export type FindTime = {
  wish: Wish
  change: (change: Partial<Wish>) => void
  people: readonly Person[]
  signals: ReadonlyMap<string, Signal>
  isKnown: (id: string) => boolean
  state: 'ready' | 'loading' | 'failed'
  retry: () => void
  suggestions: readonly Suggestion[]
  picked: Suggestion | null
  pick: (suggestion: Suggestion) => void
  interval: Interval | null
  lanes: Lanes
  isBySide: boolean
  putBySide: (isBySide: boolean) => void
  times: ReadonlyMap<string, GuestTime>
  next: Interval | null
  intervalOf: (startMs: number) => Interval
}

const OFFICE = workingHoursOf([1, 2, 3, 4, 5].map((day) => ({ day, start: 540, end: 1020 })))
const NOBODY: Busy = new Map()
const NO_TIMES: FindTime['times'] = new Map()

const covers = (spans: readonly Span[], { fromMs, toMs }: Span) => spans.some((span) => span.fromMs <= fromMs && span.toMs >= toMs)

function useTold(isNeeded: boolean, ids: readonly string[], spans: readonly Span[], { asked, events, without }: { asked: string; events: unknown; without: Meeting | null }) {
  const [told, setTold] = useState<{ who: string; spans: readonly Span[]; busy: Busy } | null>(null)
  const [failed, setFailed] = useState<string | null>(null)
  const [round, setRound] = useState(0)
  useEffect(() => {
    if (!isNeeded) return
    let isLatest = true
    loadBusy(ids, spans, without).then(
      (busy) => {
        if (!isLatest) return
        setTold({ who: ids.join(','), spans, busy })
        setFailed(null)
      },
      () => isLatest && setFailed(asked),
    )
    return () => {
      isLatest = false
    }
  }, [isNeeded, asked, events, round])
  const retry = () => {
    setFailed(null)
    setRound(round + 1)
  }
  return { told, failed, retry }
}

export function useFindTime({ env, model, range, isOpen, event, onDay }: Params): FindTime {
  const { displayZone: zone, now, myAddresses, t } = env
  const { events } = useStoreState(env.store)
  const [kept, setWish] = useState<Wish>({ guests: [], minutes: 60, isLate: false })
  const [pickedAt, setPickedAt] = useState<number | null>(null)
  const [isBySide, putBySide] = useState(true)
  const table = zoneTable(zone)
  const shown = spanOf(range, zone)
  const seen: Span = { fromMs: shown.from * 1000, toMs: shown.to * 1000 }
  const organizer = event?.organizer ? [event.organizer] : []
  const users = useUsers(people([...(event?.guests ?? []), ...organizer]))
  const known = (guest: Guest): Guest => ({ ...guest, id: users?.get(guest.email) ?? guest.email })
  const inForm = event && { ...event, guests: event.guests.map(known) }
  const wish = inForm ? { guests: inForm.guests, minutes: inForm.minutes, isLate: kept.isLate } : kept
  const fromMs = inForm ? Math.max(now, inForm.slot.fromMs) : now
  const firstDay = Math.floor(fromMs / MS_DAY) * MS_DAY
  const needed: Span[] = [{ fromMs: firstDay, toMs: firstDay + FIND_WINDOW_MS + MS_DAY }]
  const slots = inForm ? [inForm.slot] : []
  const spans = [...needed, ...slots.filter((slot) => !covers(needed, slot)), ...(isOpen ? [seen] : [])]
  const others = people([...wish.guests, ...organizer.map(known)]).filter(({ email }) => !isMe(myAddresses, email))
  const ids = others.filter(({ email }) => !isMailAddress(email)).map(({ id }) => id)
  const who = ids.join(',')
  const without = inForm?.own ?? null
  const asked = `${who} ${JSON.stringify([spans, without])}`
  const isNeeded = inForm ? users !== null && (isOpen || inForm.guests.length > 0) : isOpen
  const { told, failed, retry } = useTold(isNeeded, ids, spans, { asked, events, without })

  const [me] = env.people
  const together: Person[] = [...(me ? [me] : []), ...others.map(({ id, name, email }) => ({ id, name, email, timeZone: zone, workingHours: OFFICE, hue: hueOf(id) }))]
  const isCurrent = told?.who === who && isNeeded && [...needed, ...slots].every((span) => covers(told.spans, span))
  const own = isNeeded ? myBusy(occurrencesBetween(indexFor(events), seen.fromMs, seen.toMs, { displayZone: zone, myAddresses }), model.calendars, told?.busy.get('me') ?? [], seen, without) : []
  const busy: Busy = isCurrent ? new Map([...told.busy, ['me', own]]) : NOBODY
  const suggestions = isCurrent ? suggestionsFor(together, busy, { ...wish, now: fromMs, zone }) : []
  const picked = suggestions.find(({ startMs }) => startMs === pickedAt) ?? null
  const minute = (ms: number) => Math.round(table.instantToLocal(ms) / MS_MINUTE)
  const intervalOf = (startMs: number): Interval => ({ start: minute(startMs), end: minute(startMs + wish.minutes * MS_MINUTE), allDay: false })
  const times = inForm && isCurrent ? timesOf({ ...inForm, guests: people(inForm.guests).filter(({ email }) => !isMe(myAddresses, email)) }, busy) : NO_TIMES
  const isHindered = [...times.values()].some((time) => time === 'busy' || time === 'maybe')
  const next = isHindered && together.every(({ id }) => busy.has(id)) ? suggestions.find(({ everyoneFree }) => everyoneFree) : undefined
  const signals = personSignals(together, model.calendars, model.signals)
  return {
    wish,
    change: (change) => {
      setWish({ ...kept, ...change })
      setPickedAt(null)
    },
    people: together,
    signals,
    isKnown: (id) => id === 'me' || busy.has(id),
    state: failed === asked ? 'failed' : isCurrent ? 'ready' : 'loading',
    retry,
    suggestions,
    picked,
    pick: (suggestion) => {
      setPickedAt(suggestion.startMs)
      onDay(Math.floor(table.instantToLocal(suggestion.startMs) / MS_DAY))
    },
    isBySide: isBySide && isOpen && together.length > 1,
    putBySide,
    interval: picked ? intervalOf(picked.startMs) : null,
    times,
    next: next ? intervalOf(next.startMs) : null,
    intervalOf,
    lanes: isOpen ? together.map((person) => laneOf(person, person.id === 'me' ? t('cal.ft.you') : person.name.slice(0, 500), signals.get(person.id) ?? 'gray', busy.get(person.id) ?? [], { ...seen, ...(isCurrent && person.id !== 'me' && !busy.has(person.id) ? { note: t('cal.people.unknown') } : {}) })) : [],
  }
}
