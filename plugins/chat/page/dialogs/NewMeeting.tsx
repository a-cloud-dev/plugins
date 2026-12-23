import { Button, DateField, Dialog, Form, Row, Select, TextField, TimeField, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import { newKey, type Act, type Outcome } from '../shared/act.ts'
import { dayKey, isoAt } from '../shared/clock.ts'
import { PeoplePicker, type Chosen } from '../shared/PeoplePicker.tsx'

const REPEATS = ['', 'daily', 'workdays', 'weekly', 'monthly'] as const
const LENGTHS = ['15', '30', '45', '60', '90', '120'] as const

export function nextHalfHour(now = Date.now()): { day: string; time: string } {
  const next = new Date(Math.ceil((now + 60_000) / 1_800_000) * 1_800_000)
  const two = (value: number) => String(value).padStart(2, '0')
  return { day: dayKey(next.getTime()), time: `${two(next.getHours())}:${two(next.getMinutes())}` }
}

export function spanFrom(day: string, time: string, minutes: number): { starts_at: string; ends_at: string; local_start: string; local_end: string } | null {
  const [, hours, rest] = /^(\d{1,2}):(\d{2})$/.exec(time.trim()) ?? []
  if (day === '' || hours === undefined || Number(hours) > 23 || Number(rest) > 59) return null
  const starts_at = isoAt(day, Number(hours), Number(rest))
  const end = new Date(Date.parse(starts_at) + minutes * 60_000)
  const local = (moment: Date) => `${dayKey(moment.getTime()).replaceAll('-', '')}T${moment.toTimeString().slice(0, 8).replaceAll(':', '')}`
  return { starts_at, ends_at: end.toISOString(), local_start: local(new Date(starts_at)), local_end: local(end) }
}

export type Drawn = { day: string; time: string; minutes: number }

export function drawnOf({ start, end, allDay }: { start: string; end: string; allDay: boolean }): Drawn {
  if (allDay) return { day: start.slice(0, 10), time: '09:00', minutes: 30 }
  const minutes = Math.round((Date.parse(end) - Date.parse(start)) / 60_000)
  return { day: dayKey(Date.parse(start)), time: new Date(start).toTimeString().slice(0, 5), minutes: Math.max(15, minutes) }
}

const lengths = (minutes: string): string[] => [...new Set([...LENGTHS, minutes])].sort((one, other) => Number(one) - Number(other))

export function NewMeeting({ act, drawn, onClose }: { act: Act; drawn?: Drawn; onClose: () => void }) {
  const t = useT()
  const [title, setTitle] = useState('')
  const [about, setAbout] = useState('')
  const [people, setPeople] = useState<Chosen[]>([])
  const [start, setStart] = useState(() => drawn ?? nextHalfHour())
  const [minutes, setMinutes] = useState(String(drawn?.minutes ?? 30))
  const [repeat, setRepeat] = useState('')
  const [busy, setBusy] = useState(false)
  const [problem, setProblem] = useState('')
  const [key] = useState(newKey)
  const span = spanFrom(start.day, start.time, Number(minutes))
  const plan = async () => {
    if (!span) return
    setBusy(true)
    const { ok, reason } = await act.ask<Outcome>(post('/meetings'), { title, about, people, ...span, zone: Intl.DateTimeFormat().resolvedOptions().timeZone, repeat, key })
    setBusy(false)
    if (!ok) return setProblem(reason)
    onClose()
    act.go('/meetings')
  }
  return (
    <Dialog title={t('meeting.new')} description={t('meeting.about')} open onClose={onClose}>
      <Form label={t('meeting.new')} error={problem === '' ? undefined : problem} onSubmit={() => void plan()}>
        <TextField label={t('meeting.title')} placeholder={t('meeting.example')} value={title} onChange={setTitle} maxLength={120} autoFocus required />
        <PeoplePicker label={t('meeting.people')} chosen={people} onChange={setPeople} act={act} />
        <Row gap={2} wrap>
          <DateField label={t('remind.day')} value={start.day} min={dayKey(Date.now())} onChange={(day) => setStart({ day, time: start.time })} />
          <TimeField label={t('meeting.start')} value={start.time} onChange={(time) => setStart({ day: start.day, time })} error={span ? undefined : t('remind.badTime')} />
          <Select label={t('meeting.length')} value={minutes} options={lengths(minutes).map((value) => ({ value, label: t('meeting.minutes').replace('{count}', value) }))} onChange={setMinutes} />
          <Select label={t('meeting.repeat')} value={repeat} options={REPEATS.map((value) => ({ value, label: t(`meeting.repeat.${value === '' ? 'never' : value}`) }))} onChange={setRepeat} />
        </Row>
        <TextField label={t('meeting.words')} value={about} onChange={setAbout} multiline maxLength={2000} />
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button type="submit" variant="filled" disabled={busy || title.trim() === '' || !span}>{t('meeting.plan')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
