import { Button, DateField, Row, Stack, Text, TimeField, useState } from '@a-cloud/ui'
import type { Proposed } from '@/app/engine/model'
import type { Occurrence } from '@/app/engine/occurrence'
import { MS_DAY, zoneTable } from '@/app/engine/time'
import { useEnv, type CalendarEnv } from '@/app/state/env'
import { daysOf, proposedAt, wishOf } from '@/app/state/proposal'
import { clockOf, minutesIn } from './minutes.ts'

export function proposedText({ start, end }: Proposed, { fmt, displayZone }: CalendarEnv, allDay: boolean): string {
  const table = zoneTable(displayZone)
  const day = (seconds: number) => Math.floor(table.instantToLocal(seconds * 1000) / MS_DAY)
  const { startDay, endDay } = allDay ? daysOf({ start, end }) : { startDay: day(start), endDay: day(end) }
  return fmt.dateTimeRange(start * 1000, end * 1000, allDay, startDay, endDay)
}

type Props = { occurrence: Occurrence; proposed: Proposed | null; onPropose: (proposed: Proposed | null) => void }

export function Propose({ occurrence, proposed, onPropose }: Props) {
  const env = useEnv()
  const { t, prefs, displayZone } = env
  const [wish, setWish] = useState<ReturnType<typeof wishOf> | null>(null)
  if (wish === null) {
    return (
      <Row gap={2} align="between">
        {proposed ? <Text tone="muted" size="small">{t('cal.propose.mine', { when: proposedText(proposed, env, occurrence.allDay) })}</Text> : null}
        <Button variant="quiet" onPress={() => (proposed ? onPropose(null) : setWish(wishOf(occurrence, displayZone)))}>{t(proposed ? 'cal.propose.withdraw' : 'cal.propose')}</Button>
      </Row>
    )
  }
  const next = proposedAt(wish, occurrence, displayZone)
  const send = () => {
    if (!next) return
    setWish(null)
    onPropose(next)
  }
  return (
    <Stack gap={2}>
      <Row gap={2}>
        <DateField label={t('cal.propose.day')} value={wish.date} onChange={(date) => date !== '' && setWish({ ...wish, date })} />
        {occurrence.allDay ? null : <TimeField clock={prefs.clock} label={t('cal.propose.time')} value={clockOf(wish.minutes)} onChange={(time) => time !== '' && setWish({ ...wish, minutes: minutesIn(time) })} />}
      </Row>
      <Row gap={2} align="end">
        <Button onPress={() => setWish(null)}>{t('cal.cancel')}</Button>
        <Button variant="filled" disabled={next === null} onPress={send}>{t('cal.propose.send')}</Button>
      </Row>
    </Stack>
  )
}
