import { useEffect, useState, type ComponentProps } from '@a-cloud/ui'
import { hueOf, loadBusy, type Span } from '@/app/data/people'
import type { Suggestion } from '@/app/engine/availability'
import { indexFor, occurrencesBetween } from '@/app/engine/index'
import type { Person } from '@/app/engine/model'
import { MS_DAY, MS_MINUTE, zoneTable } from '@/app/engine/time'
import type { Guest } from '@/app/state/editorDraft'
import { useStoreState, type CalendarEnv } from '@/app/state/env'
import { isMailAddress } from '@/app/state/named'
import { workingHoursOf } from '@/app/state/work'
import { myBusy } from '@/app/views/myBusy'
import type { Interval } from '@/ui/schedule/machine'
import type { Signal } from '@/ui/theme/signal'
import { FIND_WINDOW_MS, laneOf, personSignals, suggestionsFor, type Busy } from './findTime.ts'
import { spanOf, type Model } from './useModel.ts'
import type { Range } from './views.ts'

type Lanes = NonNullable<ComponentProps<'Calendar'>['lanes']>
type Wish = { guests: readonly Guest[]; minutes: number; isLate: boolean }
type Params = { env: CalendarEnv; model: Model; range: Range; isOpen: boolean; onDay: (day: number) => void }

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
}

const OFFICE = workingHoursOf([1, 2, 3, 4, 5].map((day) => ({ day, start: 540, end: 1020 })))
const NOBODY: Busy = new Map()

export function useFindTime({ env, model, range, isOpen, onDay }: Params): FindTime {
  const { displayZone: zone, now, myAddresses, t } = env
  const { events } = useStoreState(env.store)
  const [wish, setWish] = useState<Wish>({ guests: [], minutes: 60, isLate: false })
  const [pickedAt, setPickedAt] = useState<number | null>(null)
  const [told, setTold] = useState<{ asked: string; busy: Busy } | null>(null)
  const [failed, setFailed] = useState<string | null>(null)
  const [round, setRound] = useState(0)
  const [isBySide, putBySide] = useState(true)
  const table = zoneTable(zone)
  const shown = spanOf(range, zone)
  const seen: Span = { fromMs: shown.from * 1000, toMs: shown.to * 1000 }
  const today = Math.floor(now / MS_DAY) * MS_DAY
  const ids = wish.guests.filter(({ email }) => !isMailAddress(email)).map(({ id }) => id)
  const who = ids.join(',')
  const asked = `${who} ${today} ${seen.fromMs}`
  useEffect(() => {
    if (!isOpen) return
    let isLatest = true
    loadBusy(ids, [{ fromMs: today, toMs: today + FIND_WINDOW_MS + MS_DAY }, seen]).then(
      (busy) => {
        if (!isLatest) return
        setTold({ asked: who, busy })
        setFailed(null)
      },
      () => isLatest && setFailed(asked),
    )
    return () => {
      isLatest = false
    }
  }, [isOpen, asked, events, round])

  const [me] = env.people
  const people: Person[] = [...(me ? [me] : []), ...wish.guests.map(({ id, name, email }) => ({ id, name, email, timeZone: zone, workingHours: OFFICE, hue: hueOf(id) }))]
  const isCurrent = told?.asked === who
  const own = isOpen ? myBusy(occurrencesBetween(indexFor(events), seen.fromMs, seen.toMs, { displayZone: zone, myAddresses }), model.calendars, told?.busy.get('me') ?? [], seen) : []
  const busy: Busy = isCurrent && isOpen ? new Map([...told.busy, ['me', own]]) : NOBODY
  const suggestions = isOpen && isCurrent ? suggestionsFor(people, busy, { ...wish, now, zone }) : []
  const picked = suggestions.find(({ startMs }) => startMs === pickedAt) ?? null
  const minute = (ms: number) => Math.round(table.instantToLocal(ms) / MS_MINUTE)
  const signals = personSignals(people, model.calendars, model.signals)
  return {
    wish,
    change: (change) => {
      setWish({ ...wish, ...change })
      setPickedAt(null)
    },
    people,
    signals,
    isKnown: (id) => id === 'me' || busy.has(id),
    state: failed === asked ? 'failed' : isCurrent ? 'ready' : 'loading',
    retry: () => {
      setFailed(null)
      setRound(round + 1)
    },
    suggestions,
    picked,
    pick: (suggestion) => {
      setPickedAt(suggestion.startMs)
      onDay(Math.floor(table.instantToLocal(suggestion.startMs) / MS_DAY))
    },
    isBySide: isBySide && isOpen && people.length > 1,
    putBySide,
    interval: picked ? { start: minute(picked.startMs), end: minute(picked.endMs), allDay: false } : null,
    lanes: isOpen ? people.map((person) => laneOf(person, person.id === 'me' ? t('cal.ft.you') : person.name.slice(0, 500), signals.get(person.id) ?? 'gray', busy.get(person.id) ?? [], { ...seen, ...(isCurrent && person.id !== 'me' && !busy.has(person.id) ? { note: t('cal.people.unknown') } : {}) })) : [],
  }
}
