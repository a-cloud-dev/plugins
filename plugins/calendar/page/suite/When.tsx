import { Checkbox, DateField, Row, Stack, TimeField } from '@a-cloud/ui'
import { draftFromInterval, endAfter, intervalFromDraft, withStart, type EditorDraft } from '@/app/state/editorDraft'
import { useEnv } from '@/app/state/env'
import { switched } from './switched.ts'
import type { Interval } from '@/ui/schedule/machine'

type Props = { interval: Interval; minutes: number; onChange: (interval: Interval) => void }

export function When({ interval, minutes, onChange }: Props) {
  const { t, prefs } = useEnv()
  const draft = draftFromInterval(interval, '', '')
  const put = (next: EditorDraft) => onChange(intervalFromDraft(next))
  const { allDay, startDate, endDate, startTime, endTime } = draft
  return (
    <Stack gap={2}>
      <Row gap={2}>
        <DateField label={t(allDay ? 'cal.start' : 'cal.day')} value={startDate} onChange={(date) => date && put(withStart(draft, { startDate: date }))} />
        {allDay || endDate !== startDate ? <DateField label={t('cal.end')} value={endDate} min={startDate} onChange={(date) => date && put({ ...draft, endDate: date })} /> : null}
      </Row>
      {allDay ? null : (
        <Row gap={2}>
          <TimeField clock={prefs.clock} label={t('cal.start')} value={startTime} onChange={(time) => time && put(withStart(draft, { startTime: time }))} />
          <TimeField clock={prefs.clock} label={t('cal.end')} value={endTime} onChange={(time) => time && put({ ...draft, ...endAfter(draft, time) })} />
        </Row>
      )}
      <Checkbox label={t('cal.allDay')} checked={allDay} onChange={() => onChange(switched(interval, minutes))} />
    </Stack>
  )
}
