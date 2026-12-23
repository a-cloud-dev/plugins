import { useEffect } from 'react'
import { createPortal } from 'react-dom'
import { printArea } from '@/host/link'
import { SIGNAL_BG } from '@/ui/theme/signal'
import type { Occurrence } from '../engine/occurrence'
import { dayOfYmd, isoWeekday, ymdOfDay } from '../engine/time'
import { useEnv } from '../state/env'
import { signalFor } from '../ui/palette'
import { eventsOfDay, weeksOf } from './printing'
import type { ViewState } from '../state/viewState'
import type { CalendarModel } from './useCalendarModel'

type Props = { view: ViewState; model: CalendarModel; onDone: () => void }
type Shown = { model: CalendarModel; day: number; withEnd?: boolean }

function Entry({ occurrence, model, withEnd }: { occurrence: Occurrence; model: CalendarModel; withEnd: boolean }) {
  const { t, fmt } = useEnv()
  const color = signalFor(occurrence.color ?? model.colors.get(occurrence.calendarId) ?? '')
  return (
    <li className="flex items-baseline gap-1 text-xs break-inside-avoid">
      <span aria-hidden className={`size-2 shrink-0 rounded-full print:[print-color-adjust:exact] ${SIGNAL_BG[color]}`} />
      <span className="min-w-0 wrap-anywhere">
        {occurrence.allDay ? null : <span className="tabular-nums">{withEnd ? `${fmt.time(occurrence.startMs)} – ${fmt.time(occurrence.endMs)}` : fmt.time(occurrence.startMs)} </span>}
        <span className="font-medium">{occurrence.title || t('cal.noTitle')}</span>
        {occurrence.location ? <span>{`, ${occurrence.location}`}</span> : null}
      </span>
    </li>
  )
}

function Entries({ model, day, withEnd = false }: Shown) {
  return <ul className="flex flex-col gap-0.5">{eventsOfDay(model.occurrences, day).map((occurrence) => <Entry key={occurrence.id} occurrence={occurrence} model={model} withEnd={withEnd} />)}</ul>
}

function Weeks({ model, month }: { model: CalendarModel; month: number }) {
  const { fmt } = useEnv()
  const weeks = weeksOf(model.range)
  return (
    <table className="w-full table-fixed border-collapse">
      <thead>
        <tr>{weeks[0]?.map((day) => <th key={day} className="border border-current/25 p-1 text-xs">{fmt.weekdayShort(day)}</th>)}</tr>
      </thead>
      <tbody>
        {weeks.map((week) => (
          <tr key={week[0]} className="break-inside-avoid">
            {week.map((day) => (
              <td key={day} className="h-24 border border-current/25 p-1 align-top">
                <p className={`text-xs ${ymdOfDay(day).month === month ? 'font-semibold' : 'text-subtle'}`}>{ymdOfDay(day).day}</p>
                <Entries model={model} day={day} />
              </td>
            ))}
          </tr>
        ))}
      </tbody>
    </table>
  )
}

function Columns({ model }: { model: CalendarModel }) {
  const { fmt } = useEnv()
  return (
    <table className="w-full table-fixed border-collapse">
      <thead>
        <tr>{model.days.map((day) => <th key={day} className="border border-current/25 p-1 text-xs">{`${fmt.weekdayShort(day)} ${ymdOfDay(day).day}`}</th>)}</tr>
      </thead>
      <tbody>
        <tr>{model.days.map((day) => <td key={day} className="h-96 border border-current/25 p-1 align-top"><Entries model={model} day={day} /></td>)}</tr>
      </tbody>
    </table>
  )
}

function List({ model }: { model: CalendarModel }) {
  const { t, fmt } = useEnv()
  const days = weeksOf(model.range).flat().filter((day) => eventsOfDay(model.occurrences, day).length > 0)
  if (days.length === 0) return <p>{t('cal.print.none')}</p>
  return days.map((day) => (
    <section key={day} className="mb-3 break-inside-avoid">
      <h2 className="mb-1 border-b border-current/25 text-sm font-semibold">{fmt.dayLong(day)}</h2>
      <Entries model={model} day={day} withEnd />
    </section>
  ))
}

function Year({ year }: { year: number }) {
  const { fmt, weekStart } = useEnv()
  return (
    <div className="grid grid-cols-3 gap-4">
      {Array.from({ length: 12 }, (_, at) => {
        const first = dayOfYmd(year, at + 1, 1)
        const next = at === 11 ? dayOfYmd(year + 1, 1, 1) : dayOfYmd(year, at + 2, 1)
        const lead = (isoWeekday(first) - weekStart + 7) % 7
        return (
          <section key={at} className="break-inside-avoid text-xs">
            <h2 className="mb-1 text-sm font-semibold">{fmt.monthLong(first)}</h2>
            <div className="grid grid-cols-7 text-center tabular-nums">
              {Array.from({ length: 7 }, (_day, index) => <span key={`w${index}`} className="font-semibold">{fmt.weekdayShort(first - lead + index).slice(0, 1)}</span>)}
              {Array.from({ length: lead }, (_blank, index) => <span key={`b${index}`} />)}
              {Array.from({ length: next - first }, (_day, index) => <span key={index}>{index + 1}</span>)}
            </div>
          </section>
        )
      })}
    </div>
  )
}

export function PrintSheet({ view, model, onDone }: Props) {
  const { fmt } = useEnv()
  const { year, month } = ymdOfDay(view.anchorDay)
  const isYear = view.view === 'year'
  const isMonth = view.view === 'month'
  useEffect(() => {
    window.addEventListener('afterprint', onDone, { once: true })
    printArea()
    return () => window.removeEventListener('afterprint', onDone)
  }, [])
  return createPortal(
    <div data-slot="print-sheet" className="hidden bg-white p-px text-black print:block">
      <h1 className="mb-3 text-lg font-semibold">{isYear ? year : isMonth ? fmt.monthYear(view.anchorDay) : fmt.rangeTitle(model.range.fromDay, model.range.toDay - 1)}</h1>
      {isYear ? <Year year={year} /> : isMonth ? <Weeks model={model} month={month} /> : view.view === 'agenda' || view.view === 'day' ? <List model={model} /> : <Columns model={model} />}
    </div>,
    document.body,
  )
}
