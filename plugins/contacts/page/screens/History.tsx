import { Button, DateField, Empty, Form, Row, Section, Select, Text, useState, useT, useVisit } from '@a-cloud/ui'
import { DeedList } from '../parts/EventList.tsx'
import { Pager } from '../parts/Pager.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useAct } from '../shared/act.ts'
import { asDay, instant, times } from '../shared/clock.ts'
import { count, fill } from '../shared/format.ts'
import { withQuery } from '../shared/paths.ts'
import type { Deed, Deeds, FrameData, Outcome } from '../shared/types.ts'

type HistoryData = { frame: FrameData; deeds: Deeds }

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

export function History({ frame, deeds }: HistoryData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const [asking, ask] = useState(false)
  const here = withQuery('/history', { page: deeds.page })
  const told = ({ restored, skipped }: Outcome) => (restored === 0 ? t('back.none') : skipped > 0 ? fill(t('undo.some'), { n: skipped }) : fill(t('back.done'), { n: count(t, restored) }))
  const back = async (at: string) => {
    if (!(await act.tell<Outcome>('/restore/time', { at }, told))) return
    ask(false)
    await visit('get', '/history')
  }
  const undo = async (deed: Deed) => {
    if (await act.tell<Outcome>('/undo', { step: deed.step }, ({ skipped }) => (skipped > 0 ? fill(t('undo.some'), { n: skipped }) : t('undo.done')))) await visit('get', here)
  }
  return (
    <Frame title={t('nav.history')} frame={frame} at="history" act={act} here={here} actions={deeds.total === 0 || asking ? null : <Button onPress={() => ask(true)}>{t('back.to')}</Button>} readable>
      {deeds.total === 0 ? (
        <Empty icon="clock" title={t('history.empty')} body={fill(t('history.keep'), { n: 30 })} />
      ) : (
        <Text tone="muted">{fill(t('history.keep'), { n: 30 })}</Text>
      )}
      {asking ? <Back busy={act.busy} onRun={(at) => void back(at)} onCancel={() => ask(false)} /> : null}
      {deeds.total === 0 ? null : <DeedList deeds={deeds.rows} books={frame.books.length > 1} onUndo={(deed) => void undo(deed)} />}
      <Pager events={deeds} onGo={(to) => void visit('get', withQuery('/history', { page: to }))} />
    </Frame>
  )
}
