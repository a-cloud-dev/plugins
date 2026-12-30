import { BegunFiles, Button, Checkbox, DateField, Form, List, ListItem, Page, Row, Select, Stack, Text, TextField, TimeField, useBegun, useCall, useEffect, useForm, useState, useT } from '@a-cloud/ui'
import type { CalendarInfo } from '@/engine/model'
import type { CalendarSettings } from '@/host/api'
import { choiceOf } from './choice.ts'
import { later, spanOf, stampOfMoment } from './moments.ts'

type Props = { calendars: CalendarInfo[]; settings: CalendarSettings }

function namesIn(data: unknown): [string, string][] {
  if (!Array.isArray(data)) return []
  return data.flatMap((one: unknown) => (typeof one === 'object' && one !== null && 'id' in one && 'name' in one && typeof one.id === 'string' && typeof one.name === 'string' ? [[one.id, one.name] as [string, string]] : []))
}

function useNames(people: readonly string[]) {
  const call = useCall()
  const [names, setNames] = useState<ReadonlyMap<string, string>>(new Map())
  const asked = people.filter((one) => !one.includes('@')).join(',')
  useEffect(() => {
    if (!asked) return
    void call('get', `/begin/names?q=${encodeURIComponent(asked)}`).then(({ data }) => setNames(new Map(namesIn(data))))
  }, [asked])
  return names
}

export function BeginEvent({ calendars, settings }: Props) {
  const t = useT()
  const begun = useBegun('event')
  const [span] = useState(() => spanOf(begun?.from, begun?.to))
  const [files, setFiles] = useState(begun?.files ?? [])
  const { home, options } = choiceOf(calendars)
  const about = begun?.about ?? null
  const form = useForm({
    calendarId: home,
    title: begun?.title ?? '',
    isAllDay: span.isAllDay,
    startDate: span.start.date,
    startTime: span.start.time,
    endDate: span.end.date,
    endTime: span.end.time,
    timeZone: span.zone,
    place: begun?.place ?? '',
    text: begun?.text ?? '',
    guests: begun?.people ?? [],
    files: files.map((file) => file.id),
    about,
  })
  const names = useNames(begun?.people ?? [])
  const { data, setData } = form
  const move = (date: string, time: string) => {
    const length = (Date.parse(`${data.endDate}T${data.endTime || '00:00'}:00Z`) - Date.parse(`${data.startDate}T${data.startTime || '00:00'}:00Z`)) / 60_000
    const end = later({ date, time }, Math.max(0, length))
    setData({ startDate: date, startTime: time, endDate: end.date, endTime: data.isAllDay ? '' : end.time })
  }
  const allDay = (isAllDay: boolean) => {
    if (isAllDay) return setData({ isAllDay, startTime: '', endTime: '' })
    const from = stampOfMoment({ at: `${data.startDate}T09:00`, zone: data.timeZone })
    const end = later(from, 60)
    setData({ isAllDay, startTime: from.time, endDate: end.date, endTime: end.time })
  }
  const remove = (id: string) => {
    const left = files.filter((file) => file.id !== id)
    setFiles(left)
    setData({ files: left.map((file) => file.id) })
  }
  return (
    <Page title={t('begin.event')}>
      <Form label={t('begin.event')} onSubmit={() => form.post('/begin/event')}>
        <Stack gap={3}>
          <TextField label={t('begin.title')} maxLength={500} {...form.field('title')} />
          <Checkbox label={t('begin.allDay')} checked={data.isAllDay} onChange={allDay} />
          <Row gap={2}>
            <DateField label={t('begin.start')} value={data.startDate} onChange={(date) => date && move(date, data.startTime)} />
            {data.isAllDay ? null : <TimeField label={t('begin.startTime')} clock={settings.clock} value={data.startTime} onChange={(time) => time && move(data.startDate, time)} />}
          </Row>
          <Row gap={2}>
            <DateField label={t('begin.end')} value={data.endDate} min={data.startDate} onChange={(date) => date && setData({ endDate: date })} />
            {data.isAllDay ? null : <TimeField label={t('begin.endTime')} clock={settings.clock} value={data.endTime} onChange={(time) => time && setData({ endTime: time })} />}
          </Row>
          {span.isProposed ? <Text tone="muted" size="small">{t('begin.proposed')}</Text> : null}
          {data.guests.length > 0 ? (
            <List label={t('begin.guests')}>
              {data.guests.map((guest) => {
                const name = (names.get(guest) ?? guest).slice(0, 500)
                return <ListItem key={guest} title={name} actions={[{ id: 'remove', icon: 'close', label: t('begin.guests.remove').replace('{name}', name) }]} onAction={() => setData({ guests: data.guests.filter((one) => one !== guest) })} />
              })}
            </List>
          ) : null}
          <TextField label={t('begin.place')} maxLength={500} {...form.field('place')} />
          <TextField multiline label={t('begin.text')} value={data.text} maxLength={20_000} onChange={(text) => setData({ text })} />
          <BegunFiles files={files} onRemove={remove} />
          {about ? <Row><Button variant="quiet" to={about.to}>{`${t('begin.from')}: ${about.title}`.slice(0, 500)}</Button></Row> : null}
          <Select label={t('begin.calendar')} value={data.calendarId} options={options} onChange={(calendarId) => setData({ calendarId })} />
          {form.error ? <Text tone="danger">{form.error}</Text> : null}
          <Row align="end"><Button type="submit" variant="filled" disabled={form.processing}>{t('begin.save')}</Button></Row>
        </Stack>
      </Form>
    </Page>
  )
}
