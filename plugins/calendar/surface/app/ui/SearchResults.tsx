import { useEffect, useRef, useState } from 'react'
import { CircleCheckIcon, CircleIcon, XIcon } from 'lucide-react'
import type { Task } from '@/host/api'
import { hear, tell } from '@/host/link'
import { IconButton } from '@/ui/Button'
import { cn } from '@/ui/cn'
import { RowButton } from '@/ui/kit'
import { Dot } from '@/ui/kit/Dot'
import { moveFocus, useHotkeys } from '@/ui/hooks/useHotkeys'
import { SIGNAL_TEXT } from '@/ui/theme/signal'
import { reasonOf, termsOf } from '../engine/matching'
import type { Occurrence } from '../engine/occurrence'
import { useEnv, useStoreState, useTaskState } from '../state/env'
import { keyOf, tasksAbout } from '../state/taskTimes'
import { dueWords } from '../state/taskWords'
import { isSearched, useFound } from '../state/useFound'
import { signalFor } from './palette'

type Asked = { text: string; isEntered: boolean }
type Props = { place: string; onPick: (found: Occurrence) => void; onTask: (key: string) => void }

const NOTHING: Asked = { text: '', isEntered: false }
const HIT = '[data-hit]'
const MOST_TASKS = 20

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

function TaskHit({ task, isNext, onPick }: { task: Task; isNext: boolean; onPick: () => void }) {
  const env = useEnv()
  const { t, store } = env
  const calendar = useStoreState(store).calendars.find((candidate) => candidate.id === task.calendarId)
  const Mark = task.doneAt === null ? CircleIcon : CircleCheckIcon
  const about = [t('cal.tasks.name'), task.doneAt === null ? '' : t('cal.tasks.group.done'), task.due ? dueWords(task.due, env) : ''].filter(Boolean).join(' · ')
  return (
    <RowButton data-hit data-awaits-focus={isNext || undefined} className="h-auto min-h-12 gap-3 px-2 py-1.5" onClick={onPick}>
      <Mark aria-hidden className={cn('-mx-1 size-4 flex-none', SIGNAL_TEXT[signalFor(calendar?.color ?? '')])} />
      <span className="min-w-0 flex-1 text-left">
        <span className="block truncate text-sm font-medium">{task.title || t('cal.noTitle')}</span>
        <span className="block truncate text-xs text-muted-foreground">{about}</span>
      </span>
    </RowButton>
  )
}

export function SearchResults({ place, onPick, onTask }: Props) {
  const { t, tasks: store, displayZone, now } = useEnv()
  const { tasks: all } = useTaskState(store)
  const [asked, setAsked] = useState(NOTHING)
  const found = useFound(asked.text)
  const isOpen = isSearched(asked.text)
  const tasks = isOpen ? tasksAbout(all, asked.text, displayZone, now).slice(0, MOST_TASKS) : []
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
          <h2 className="min-w-0 flex-1 truncate px-2 text-md font-semibold" role="status">{found?.hits.length === 0 && tasks.length === 0 ? t('cal.search.none') : t('cal.search.found', { text: asked.text })}</h2>
          <IconButton small icon={XIcon} label={t('cal.close')} onClick={close} />
        </div>
        <ul>
          {tasks.map((task, at) => (
            <li key={keyOf(task)}>
              <TaskHit
                task={task}
                isNext={isReady && at === 0}
                onPick={() => {
                  close()
                  onTask(keyOf(task))
                }}
              />
            </li>
          ))}
          {found?.hits.map((hit, at) => (
            <li key={hit.id}>
              <Hit
                hit={hit}
                text={found.text}
                isNext={isReady && at === 0 && tasks.length === 0}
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
