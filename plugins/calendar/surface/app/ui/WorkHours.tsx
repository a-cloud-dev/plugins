import { PlusIcon, XIcon } from 'lucide-react'
import { IconButton } from '@/ui/Button'
import { Checkbox } from '@/ui/Fields'
import { TimeField } from '@/ui/kit'
import type { WorkSpan } from '@/host/api'
import { useEnv } from '../state/env'
import { clockOf } from './clock'
import { spansOf, withDay } from '../state/work'

type DayProps = { day: number; spans: readonly WorkSpan[]; onChange: (spans: WorkSpan[]) => void }

function Day({ day, spans, onChange }: DayProps) {
  const { t, fmt } = useEnv()
  const name = fmt.weekdayLong(day + 3)
  const last = spans[spans.length - 1]
  const edit = (at: number, change: Partial<WorkSpan>) => onChange(spans.map((span, index) => (index === at ? { ...span, ...change } : span)))
  return (
    <div role="group" aria-label={name} className="flex min-h-row flex-wrap items-start gap-x-3 gap-y-1 border-b border-border py-1.5 last:border-b-0">
      <div className="flex-1 pt-1 sm:w-32 sm:flex-none">
        <Checkbox label={name} checked={spans.length > 0} onChange={(event) => onChange(event.target.checked ? [{ day, start: 540, end: 1020 }] : [])} />
      </div>
      <div className="order-last flex basis-full flex-col gap-1 pl-6 empty:hidden sm:order-none sm:flex-1 sm:basis-0 sm:pl-0 sm:empty:flex">
        {spans.map((span, at) => (
          <div key={at} className="flex items-center gap-1">
            <div className="w-24"><TimeField {...clockOf(fmt)} label={`${name} · ${t('cal.start')}`} value={span.start} onChange={(start) => edit(at, { start })} /></div>
            <span aria-hidden>–</span>
            <div className="w-24"><TimeField {...clockOf(fmt)} label={`${name} · ${t('cal.end')}`} value={span.end} onChange={(end) => edit(at, { end: end === 0 ? 1440 : end })} /></div>
            {at > 0 ? <IconButton small icon={XIcon} label={t('cal.work.remove')} onClick={() => onChange(spans.filter((_, index) => index !== at))} /> : null}
          </div>
        ))}
      </div>
      {last && spans.length < 3 && last.end < 1380 ? <IconButton small icon={PlusIcon} label={t('cal.work.add', { day: name })} onClick={() => onChange([...spans, { day, start: last.end + 60, end: Math.min(1440, last.end + 180) }])} /> : <span className="size-7" />}
    </div>
  )
}

export function WorkHours({ work, onChange }: { work: readonly WorkSpan[]; onChange: (work: WorkSpan[]) => void }) {
  return <div>{[1, 2, 3, 4, 5, 6, 7].map((day) => <Day key={day} day={day} spans={spansOf(work, day)} onChange={(spans) => onChange(withDay(work, day, spans))} />)}</div>
}
