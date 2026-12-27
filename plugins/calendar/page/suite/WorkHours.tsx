import { Button, Menu, Properties, Property, Row, Stack, Text, TimeField, useState } from '@a-cloud/ui'
import type { WorkSpan } from '@/host/api'
import { useEnv } from '@/app/state/env'
import { isWorkable, spansOf, withDay } from '@/app/state/work'
import { clockOf, minutesIn } from './minutes.ts'

type Spans = readonly WorkSpan[]

const WEEK = [1, 2, 3, 4, 5, 6, 7]
const OFFICE = { start: 540, end: 1020 }
const WHOLE_DAY = 1440
const MOST_SPANS = 3
const LATEST_START = 1380

const endOf = (time: string) => minutesIn(time) || WHOLE_DAY

function Day({ day, spans, onChange }: { day: number; spans: Spans; onChange: (spans: WorkSpan[]) => void }) {
  const { t, fmt, prefs } = useEnv()
  const name = fmt.weekdayLong(day + 3)
  const last = spans.at(-1)
  const edit = (at: number, change: Partial<WorkSpan>) => onChange(spans.map((span, index) => (index === at ? { ...span, ...change } : span)))
  const add = ({ end }: WorkSpan) => onChange([...spans, { day, start: end + 60, end: Math.min(WHOLE_DAY, end + 180) }])
  const isAddable = last !== undefined && spans.length < MOST_SPANS && last.end < LATEST_START
  const choices = [...(isAddable ? [{ id: 'add', label: t('cal.work.add', { day: name }) }] : []), { id: 'remove', label: t('cal.work.remove') }]
  return (
    <Property label={name}>
      {last === undefined ? <Button variant="quiet" onPress={() => onChange([{ day, ...OFFICE }])}>{t('cal.work.none')}</Button> : null}
      <Stack gap={1}>
        {spans.map((span, at) => (
          <Row key={at} gap={1}>
            <TimeField clock={prefs.clock} label={`${name} · ${t('cal.start')}`} value={clockOf(span.start)} onChange={(time) => time !== '' && edit(at, { start: minutesIn(time) })} />
            <TimeField clock={prefs.clock} label={`${name} · ${t('cal.end')}`} value={clockOf(span.end % WHOLE_DAY)} onChange={(time) => time !== '' && edit(at, { end: endOf(time) })} />
            <Menu icon="more" label={`${name} · ${t('cal.more')}`} items={choices} onChoose={(id) => (id === 'add' && last ? add(last) : onChange(spans.filter((_, index) => index !== at)))} />
          </Row>
        ))}
      </Stack>
    </Property>
  )
}

export function WorkHours({ onChange }: { onChange: (work: WorkSpan[]) => void }) {
  const { t, prefs } = useEnv()
  const [wrong, setWrong] = useState<WorkSpan[] | null>(null)
  const work = wrong ?? prefs.work
  const take = (next: WorkSpan[]) => {
    const isFine = isWorkable(next)
    setWrong(isFine ? null : next)
    if (isFine) onChange(next)
  }
  return (
    <Stack gap={2}>
      <Properties>{WEEK.map((day) => <Day key={day} day={day} spans={spansOf(work, day)} onChange={(spans) => take(withDay(work, day, spans))} />)}</Properties>
      {wrong ? <Text tone="danger">{t('cal.work.wrong')}</Text> : null}
    </Stack>
  )
}
