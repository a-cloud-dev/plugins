import { AppHeader, Button, DateField, Form, Row, Section, Select, Text, useState, useT, useVisit } from '@a-cloud/ui'
import { EventList } from '../parts/EventList.tsx'
import { Pager } from '../parts/Pager.tsx'
import { Bar } from '../shared/Bar.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useAct } from '../shared/act.ts'
import { asDay, instant, times } from '../shared/clock.ts'
import { count, fill } from '../shared/format.ts'
import { withQuery } from '../shared/paths.ts'
import type { Event, Events, FrameData, Outcome } from '../shared/types.ts'

export type HistoryData = { frame: FrameData; events: Events }

const MINUTES: Record<string, number> = { ten: 10, hour: 60, yesterday: 1440, week: 10_080 }

function Back({ onRun, onCancel, busy }: { onRun: (at: string) => void; onCancel: () => void; busy: boolean }) {
  const t = useT()
  const [day, setDay] = useState(asDay(new Date()))
  const [time, setTime] = useState('00:00')
  const chosen = instant(day, time)
  return (
    <Section title={t('back.to')} hint={t('back.hint')}>
      <Form label={t('back.to')} onSubmit={() => (chosen ? onRun(chosen) : undefined)}>
        <Row gap={2} wrap>
          {Object.entries(MINUTES).map(([key, minutes]) => (
            <Button key={key} disabled={busy} onPress={() => onRun(new Date(Date.now() - minutes * 60_000).toISOString())}>
              {t(`back.${key}`)}
            </Button>
          ))}
        </Row>
        <Row gap={2}>
          <DateField label={t('back.day')} value={day} min={asDay(new Date(Date.now() - 29 * 86_400_000))} onChange={setDay} />
          <Select label={t('back.time')} value={time} options={times()} onChange={setTime} />
        </Row>
        <Row gap={2}>
          <Button onPress={onCancel}>{t('cancel')}</Button>
          <Button type="submit" variant="filled" disabled={busy || chosen === null}>
            {t('back.run')}
          </Button>
        </Row>
      </Form>
    </Section>
  )
}

export function History({ frame, events }: HistoryData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const [asking, ask] = useState(false)
  const here = withQuery('/history', { page: events.page })
  const told = ({ restored, skipped }: Outcome) => (restored === 0 ? t('back.none') : skipped > 0 ? fill(t('undo.some'), { n: skipped }) : fill(t('back.done'), { n: count(t, restored) }))
  const back = async (at: string) => {
    if (!(await act.tell<Outcome>('/restore/time', { at }, told))) return
    ask(false)
    await visit('get', '/history')
  }
  const restore = async (event: Event) => {
    if (await act.tell<Outcome>('/restore', { ids: [event.id] }, ({ restored }) => t(restored > 0 ? 'restore.done' : 'restore.none'))) await visit('get', here)
  }
  return (
    <Frame title={t('nav.history')} frame={frame} at="history" act={act} here={here} readable>
      <AppHeader title={t('nav.history')}>
        <Bar>
          {events.total > 0 && !asking ? <Button onPress={() => ask(true)}>{t('back.to')}</Button> : null}
        </Bar>
      </AppHeader>
      {asking ? <Back busy={act.busy} onRun={(at) => void back(at)} onCancel={() => ask(false)} /> : null}
      <Text tone="muted">{fill(t('history.keep'), { n: 30 })}</Text>
      <EventList label={t('nav.history')} events={events.rows} named books={frame.books.length > 1} onRestore={(event) => void restore(event)} />
      <Pager path="/history" events={events} />
    </Frame>
  )
}
