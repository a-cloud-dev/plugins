import { useEffect, useRef, useState } from 'react'
import { XIcon } from 'lucide-react'
import { hear, tell } from '@/host/link'
import { IconButton } from '@/ui/Button'
import { RowButton } from '@/ui/kit'
import { Dot } from '@/ui/kit/Dot'
import { moveFocus, useHotkeys } from '@/ui/hooks/useHotkeys'
import { reasonOf, termsOf } from '../engine/matching'
import type { Occurrence } from '../engine/occurrence'
import { useEnv, useStoreState } from '../state/env'
import { isSearched, useFound } from '../state/useFound'
import { signalFor } from './palette'

type Asked = { text: string; isEntered: boolean }
type Props = { place: string; onPick: (found: Occurrence) => void }

const NOTHING: Asked = { text: '', isEntered: false }
const HIT = '[data-hit]'

function Hit({ hit, text, isNext, onPick }: { hit: Occurrence; text: string; isNext: boolean; onPick: () => void }) {
  const { t, fmt, store } = useEnv()
  const calendar = useStoreState(store).calendars.find((candidate) => candidate.id === hit.calendarId)
  const when = hit.allDay ? fmt.dayLong(hit.startDay) : `${fmt.dayLong(hit.startDay)}, ${fmt.time(hit.startMs)}`
  const reason = reasonOf(hit.fields, termsOf(text))
  return (
    <RowButton data-hit data-awaits-focus={isNext || undefined} className="h-auto min-h-12 gap-3 px-2 py-1.5" onClick={onPick}>
      <Dot signal={signalFor(hit.color ?? calendar?.color ?? '')} />
      <span className="min-w-0 flex-1 text-left">
        <span className="block truncate text-sm font-medium">{hit.title || t('cal.noTitle')}</span>
        <span className="block truncate text-xs text-muted-foreground">{hit.location ? `${when} · ${hit.location}` : when}</span>
        {reason && <span className="block truncate text-xs text-muted-foreground">{reason}</span>}
      </span>
    </RowButton>
  )
}

export function SearchResults({ place, onPick }: Props) {
  const { t } = useEnv()
  const [asked, setAsked] = useState(NOTHING)
  const found = useFound(asked.text)
  const isOpen = isSearched(asked.text)
  const close = () => {
    setAsked(NOTHING)
    tell('searched')
  }
  useEffect(() => hear<Asked>('search', setAsked), [])
  const known = useRef(place)
  useEffect(() => {
    if (known.current === place) return
    known.current = place
    if (isOpen) close()
  }, [place])
  const isReady = asked.isEntered && found?.text === asked.text
  useEffect(() => {
    if (isReady) document.querySelector<HTMLElement>(HIT)?.focus()
  }, [isReady])
  useHotkeys((event) => {
    if (event.key === 'Escape') close()
    else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') moveFocus(HIT, event.key === 'ArrowDown' ? 1 : -1)
    else return
    event.preventDefault()
  }, isOpen)
  if (!isOpen) return null
  return (
    <section aria-label={t('cal.search.found', { text: asked.text })} className="scroll-thin absolute inset-0 z-20 overflow-y-auto bg-background px-4 pt-14 pb-20">
      <div className="mx-auto max-w-3xl">
        <div className="mb-2 flex items-center gap-2">
          <h2 className="min-w-0 flex-1 truncate px-2 text-md font-semibold" role="status">{found?.hits.length === 0 ? t('cal.search.none') : t('cal.search.found', { text: asked.text })}</h2>
          <IconButton small icon={XIcon} label={t('cal.close')} onClick={close} />
        </div>
        <ul>
          {found?.hits.map((hit, at) => (
            <li key={hit.id}>
              <Hit
                hit={hit}
                text={found.text}
                isNext={isReady && at === 0}
                onPick={() => {
                  close()
                  onPick(hit)
                }}
              />
            </li>
          ))}
        </ul>
      </div>
    </section>
  )
}
