import { useEffect, useRef, useState } from 'react'
import { SearchIcon } from 'lucide-react'
import { call } from '@/host/link'
import { IconButton } from '@/ui/Button'
import { Popover } from '@/ui/Popover'
import { RowButton, SearchField } from '@/ui/kit'
import { Dot } from '@/ui/kit/Dot'
import { useHotkeys } from '@/ui/hooks/useHotkeys'
import type { CalendarEvent } from '../engine/model'
import { byNearness } from '../engine/nearest'
import type { Occurrence } from '../engine/occurrence'
import { useEnv, useStoreState } from '../state/env'
import { signalFor } from './palette'

export type Pick = (found: Occurrence) => void

const PAUSE_MS = 200
const SHORTEST = 2
const MOST_HITS = 50

type Found = { text: string; hits: Occurrence[] }

function useFound(text: string): Found | null {
  const { now, displayZone, myAddresses } = useEnv()
  const [found, setFound] = useState<Found | null>(null)
  useEffect(() => {
    if (text.trim().length < SHORTEST) return setFound(null)
    let isLatest = true
    const show = (events: CalendarEvent[]) => isLatest && setFound({ text, hits: byNearness(events, now, { displayZone, myAddresses }).slice(0, MOST_HITS) })
    const timer = setTimeout(() => void call<CalendarEvent[]>('get', `/search?${new URLSearchParams({ q: text }).toString()}`).then(show, () => show([])), PAUSE_MS)
    return () => {
      isLatest = false
      clearTimeout(timer)
    }
  }, [text])
  return found
}

function Hit({ hit, onPick }: { hit: Occurrence; onPick: Pick }) {
  const { t, fmt, store } = useEnv()
  const calendar = useStoreState(store).calendars.find((candidate) => candidate.id === hit.calendarId)
  const when = hit.allDay ? fmt.dayLong(hit.startDay) : `${fmt.dayLong(hit.startDay)}, ${fmt.time(hit.startMs)}`
  return (
    <RowButton className="h-12 gap-3 px-2" onClick={() => onPick(hit)}>
      <Dot signal={signalFor(calendar?.color ?? '')} />
      <span className="min-w-0 flex-1 text-left">
        <span className="block truncate text-sm">{hit.title || t('cal.noTitle')}</span>
        <span className="block truncate text-xs text-muted-foreground">{hit.location ? `${when} · ${hit.location}` : when}</span>
      </span>
    </RowButton>
  )
}

export function SearchBox({ onPick }: { onPick: Pick }) {
  const { t } = useEnv()
  const [open, setOpen] = useState(false)
  const [text, setText] = useState('')
  const input = useRef<HTMLInputElement>(null)
  const [isEntered, setEntered] = useState(false)
  const found = useFound(text)
  useHotkeys((event) => {
    if (event.key !== '/' || event.metaKey || event.ctrlKey) return
    event.preventDefault()
    setOpen(true)
  })
  const pick: Pick = (hit) => {
    setOpen(false)
    onPick(hit)
  }
  const write = (typed: string) => {
    setEntered(false)
    setText(typed)
  }
  const first = found?.text === text ? found.hits[0] : undefined
  useEffect(() => {
    if (!isEntered || !first) return
    setEntered(false)
    pick(first)
  }, [isEntered, first])
  return (
    <Popover open={open} onOpenChange={setOpen} align="end" size="wide" label={t('cal.search')} trigger={<IconButton small icon={SearchIcon} label={`${t('cal.search')} (/)`} />}>
      <SearchField inputRef={input} label={t('cal.search')} placeholder={t('cal.search')} value={text} onChange={write} onKeyDown={(event) => event.key === 'Enter' && setEntered(true)} onClear={() => write('')} clearLabel={t('cal.close')} />
      <ul className="scroll-thin mt-1 max-h-96 overflow-y-auto">
        {found?.hits.length === 0 ? <li className="p-3 text-sm text-muted-foreground">{t('cal.search.none')}</li> : null}
        {found?.hits.map((hit) => <li key={hit.id}><Hit hit={hit} onPick={pick} /></li>)}
      </ul>
    </Popover>
  )
}
