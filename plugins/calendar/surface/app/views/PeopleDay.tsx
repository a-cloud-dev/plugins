import { useEffect, useRef, type MouseEvent } from 'react'
import { cn } from '@/ui/cn'
import { SIGNAL_BG } from '@/ui/theme/signal'
import { MS_DAY, MS_MINUTE, zoneTable } from '../engine/time'
import type { CalendarEnv } from '../state/env'
import { usualMinutes } from '../state/reminders'
import { hourHeightOf, type ViewState } from '../state/viewState'
import { signalFor } from '../ui/palette'
import type { createActions } from './pageActions'
import { columnsOf, type PersonColumn, type Placed } from './personColumns'
import type { CalendarModel } from './useCalendarModel'

type Props = { env: CalendarEnv; view: ViewState; model: CalendarModel; actions: ReturnType<typeof createActions> }
type Point = { x: number; y: number }

const HOURS = Array.from({ length: 24 }, (_, hour) => hour)
const STEP = 15

function BlockBox({ block, env, model, hour, onOpen }: { block: Placed; env: CalendarEnv; model: CalendarModel; hour: number; onOpen: (id: string, at: Point) => void }) {
  const { t, fmt } = env
  const { occurrence, column, columns } = block
  const style = { top: (block.start / 60) * hour, height: Math.max(16, ((block.end - block.start) / 60) * hour - 2), left: `${(column / columns) * 100}%`, width: `calc(${100 / columns}% - 2px)` }
  if (!occurrence) {
    return <div style={style} className={cn('absolute overflow-hidden rounded-sm border border-border bg-muted px-1.5 text-xs text-muted-foreground', block.tentative && 'border-dashed')}>{t(block.tentative ? 'cal.ft.tentative' : 'cal.busy')}</div>
  }
  const title = occurrence.title || t('cal.noTitle')
  return (
    <button type="button" style={style} aria-label={`${title}, ${fmt.dateTimeRange(occurrence.startMs, occurrence.endMs, false, occurrence.startDay, occurrence.endDay)}`} onClick={(event) => { event.stopPropagation(); onOpen(occurrence.id, { x: event.clientX, y: event.clientY }) }} className="absolute flex cursor-pointer gap-1.5 overflow-hidden rounded-sm border border-border bg-card text-left text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring">
      <span aria-hidden className={cn('w-1 shrink-0', SIGNAL_BG[signalFor(occurrence.color ?? model.colors.get(occurrence.calendarId) ?? '')])} />
      <span className="min-w-0 truncate font-medium">{title}</span>
    </button>
  )
}

function Column({ person, env, model, hour, nowMinute, onSlot, onOpen }: { person: PersonColumn; env: CalendarEnv; model: CalendarModel; hour: number; nowMinute: number | null; onSlot: (minute: number, at: Point) => void; onOpen: (id: string, at: Point) => void }) {
  const pick = (event: MouseEvent<HTMLDivElement>) => {
    const { top } = event.currentTarget.getBoundingClientRect()
    onSlot(Math.floor(((event.clientY - top) / hour) * (60 / STEP)) * STEP, { x: event.clientX, y: event.clientY })
  }
  return (
    <div role="group" aria-label={person.name} onClick={pick} className="relative min-w-36 flex-1 border-l border-border bg-sidebar" style={{ height: 24 * hour }}>
      {person.open.map(([start, end]) => <div key={start} aria-hidden className="absolute inset-x-0 bg-background" style={{ top: (start / 60) * hour, height: ((end - start) / 60) * hour }} />)}
      {HOURS.map((at) => <div key={at} aria-hidden className="absolute inset-x-0 border-t border-border" style={{ top: at * hour }} />)}
      {person.blocks.map((block) => <BlockBox key={block.key} block={block} env={env} model={model} hour={hour} onOpen={onOpen} />)}
      {nowMinute === null ? null : <div aria-hidden className="absolute inset-x-0 border-t-2 border-destructive" style={{ top: (nowMinute / 60) * hour }} />}
    </div>
  )
}

export function PeopleDay({ env, view, model, actions }: Props) {
  const { t, fmt, now, displayZone, prefs } = env
  const scroller = useRef<HTMLDivElement>(null)
  const { anchorDay } = view
  const hourHeight = hourHeightOf(view.hourHeight, env.prefs.compact)
  const people = columnsOf({ lanes: model.lanes, occurrences: model.occurrences, calendars: model.state.calendars, known: new Set(env.busy.keys()), day: anchorDay, zone: displayZone })
  const nowMinute = model.today === anchorDay ? (zoneTable(displayZone).instantToLocal(now) - anchorDay * MS_DAY) / MS_MINUTE : null
  useEffect(() => {
    if (scroller.current) scroller.current.scrollTop = (model.workStart / 60 - 1) * hourHeight
  }, [])
  const create = (minute: number, at: Point) => {
    const start = anchorDay * 1440 + minute
    actions.openQuick({ start, end: start + usualMinutes(prefs), allDay: false }, at, view.findTime.people)
  }
  return (
    <div ref={scroller} role="region" aria-label={t('cal.people.day')} tabIndex={0} className="scroll-thin min-h-0 flex-1 overflow-auto outline-none">
      <div className="sticky top-0 z-20 flex w-max min-w-full border-b border-border bg-background">
        <div className="sticky left-0 w-14 shrink-0 bg-background" />
        {people.map((person) => (
          <div key={person.key} className="min-w-36 flex-1 border-l border-border px-2 py-1.5">
            <p className="truncate text-sm font-medium">{person.key === 'me' ? t('cal.ft.you') : person.name}</p>
            {person.isKnown ? null : <p className="truncate text-xs text-muted-foreground">{t('cal.people.unknown')}</p>}
          </div>
        ))}
      </div>
      <div className="flex w-max min-w-full">
        <div className="sticky left-0 z-10 w-14 shrink-0 bg-background" style={{ height: 24 * hourHeight }}>
          {HOURS.slice(1).map((hour) => <span key={hour} className="absolute right-2 -translate-y-1/2 text-xs whitespace-nowrap text-subtle tabular-nums" style={{ top: hour * hourHeight }}>{fmt.hourLabel(hour)}</span>)}
        </div>
        {people.map((person) => <Column key={person.key} person={person} env={env} model={model} hour={hourHeight} nowMinute={nowMinute} onSlot={create} onOpen={actions.open} />)}
      </div>
    </div>
  )
}
