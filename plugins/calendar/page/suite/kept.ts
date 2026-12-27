import { useEffect, useRef, useState } from '@a-cloud/ui'
import type { EventRange } from '@/host/api'
import { loadRange } from '@/data/loadRange'
import type { CalendarStore } from '@/state/store'
import { calmed } from '../pace.ts'
import { gapsIn, holds, joined, widened, type Span } from './spans.ts'

export type Drawn = Span & { range: EventRange }
export type Loading = 'ready' | 'loading' | 'failed'

const DAY = 86_400
const AHEAD_AT_LEAST = 21 * DAY
const BEFORE_ASKING_AHEAD_MS = 150
const CALM_MS = 2500

const read = (span: Span, store: CalendarStore) => {
  const since = store.now()
  return loadRange(span.from * 1000, span.to * 1000, (events) => store.mergeEvents(events, since))
}

export function useKeptEvents(store: CalendarStore, drawn: Drawn, visible: Span, seen: number, onChanged: () => void): { loading: Loading; retry: () => void } {
  const [loaded, setLoaded] = useState<readonly Span[]>(drawn.range.next === null ? [{ from: drawn.from, to: drawn.to }] : [])
  const [failed, setFailed] = useState(false)
  const [isOutdated, setOutdated] = useState(false)
  const onTheWay = useRef<readonly Span[]>([])
  const now = useRef({ visible, onChanged })
  now.current = { visible, onChanged }
  const { from, to } = visible

  const fetch = async (wanted: Span, isAhead = false) => {
    const gaps = gapsIn([...loaded, ...onTheWay.current], wanted)
    if (gaps.length === 0) return
    onTheWay.current = [...onTheWay.current, ...gaps]
    const done = await Promise.all(gaps.map((gap) => read(gap, store).then(() => gap, () => null)))
    onTheWay.current = onTheWay.current.filter((span) => !gaps.includes(span))
    setLoaded((held) => joined([...held, ...done.filter((gap) => gap !== null)]))
    if (!isAhead) setFailed(done.includes(null))
  }
  const [renew] = useState(() => {
    const again = calmed(async () => {
      const wanted = widened(now.current.visible, AHEAD_AT_LEAST)
      const today = { from: Math.floor(Date.now() / 1000) - DAY, to: Math.floor(Date.now() / 1000) + 8 * DAY }
      const spans = joined([wanted, today])
      now.current.onChanged()
      const isTaken = await store.refresh(async () => {
        const found = new Map<string, EventRange['events'][number]>()
        for (const span of spans) await loadRange(span.from * 1000, span.to * 1000, (events) => events.forEach((event) => found.set(event.id, event)))
        return [...found.values()]
      }).catch(() => null)
      setOutdated(isTaken === null)
      if (isTaken) setLoaded(spans)
      if (isTaken === false) again()
    }, CALM_MS)
    return again
  })

  const isHeld = holds(loaded, visible)
  useEffect(() => {
    void fetch({ from, to })
    const ahead = setTimeout(() => {
      const next = Math.max(to - from, AHEAD_AT_LEAST)
      if (!holds(loaded, widened({ from, to }, to - from))) void fetch(widened({ from, to }, next), true)
    }, BEFORE_ASKING_AHEAD_MS)
    return () => clearTimeout(ahead)
  }, [from, to, isHeld])
  const last = useRef(seen)
  useEffect(() => {
    if (last.current === seen) return
    last.current = seen
    renew()
  }, [seen])
  const loading = isHeld ? (isOutdated ? 'failed' : 'ready') : failed ? 'failed' : 'loading'
  return { loading, retry: isHeld ? renew : () => void fetch({ from, to }) }
}
