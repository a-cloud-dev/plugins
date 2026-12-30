import { Button, DateField, Form, IconButton, Page, Row, Select, Stack, Text, TextField, TimeField, useBegun, useForm, useState, useT } from '@a-cloud/ui'
import type { CalendarInfo } from '@/engine/model'
import type { CalendarSettings } from '@/host/api'
import { choiceOf } from './choice.ts'
import { HERE, stampOfMoment } from './moments.ts'

type Props = { lists: CalendarInfo[]; settings: CalendarSettings }

export function BeginTask({ lists, settings }: Props) {
  const t = useT()
  const begun = useBegun('task')
  const [due] = useState(() => (begun?.due ? stampOfMoment(begun.due) : { date: '', time: '' }))
  const { home, options } = choiceOf(lists)
  const about = begun?.about ?? null
  const form = useForm({
    calendarId: home,
    uid: crypto.randomUUID(),
    title: begun?.title ?? '',
    text: begun?.text ?? '',
    dueDate: due.date,
    dueTime: due.time,
    timeZone: begun?.due && 'zone' in begun.due ? begun.due.zone : HERE,
    about,
  })
  const { data, setData } = form
  return (
    <Page title={t('begin.task')}>
      <Form label={t('begin.task')} onSubmit={() => form.post('/begin/task')}>
        <Stack gap={3}>
          <TextField label={t('begin.title')} maxLength={500} {...form.field('title')} />
          <Row gap={2} align="end">
            <DateField label={t('begin.due')} value={data.dueDate} onChange={(date) => setData({ dueDate: date ?? '' })} />
            {data.dueDate ? <TimeField label={t('begin.dueTime')} clock={settings.clock} value={data.dueTime} onChange={(time) => setData({ dueTime: time ?? '' })} /> : null}
            {data.dueDate ? <IconButton icon="close" label={t('begin.noDate')} onPress={() => setData({ dueDate: '', dueTime: '' })} /> : null}
          </Row>
          <TextField multiline label={t('begin.text')} value={data.text} maxLength={20_000} onChange={(text) => setData({ text })} />
          {about ? <Row><Button variant="quiet" to={about.to}>{`${t('begin.from')}: ${about.title}`.slice(0, 500)}</Button></Row> : null}
          <Select label={t('begin.list')} value={data.calendarId} options={options} onChange={(calendarId) => setData({ calendarId })} />
          {form.error ? <Text tone="danger">{form.error}</Text> : null}
          <Row align="end"><Button type="submit" variant="filled" disabled={form.processing || !data.calendarId}>{t('begin.save')}</Button></Row>
        </Stack>
      </Form>
    </Page>
  )
}
