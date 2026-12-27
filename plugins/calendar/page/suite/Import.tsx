import { Button, Dialog, FileField, ProgressBar, Row, Stack, Text, useCall, useState } from '@a-cloud/ui'
import { calendarsApi } from '@/app/data/calendars'
import { icsOfCsv } from '@/app/data/csv'
import type { CalendarInfo } from '@/app/engine/model'
import { useEnv } from '@/app/state/env'

type Props = { calendar: CalendarInfo; tell: (message: string) => void; onDone: () => void; onClose: () => void }

const ACCEPTED = '.ics,.csv,text/calendar,text/csv'

export function Import({ calendar, tell, onDone, onClose }: Props) {
  const { t, displayZone } = useEnv()
  const call = useCall()
  const [percent, setPercent] = useState<number | null>(null)
  const [error, setError] = useState<string | null>(null)
  const take = async (files: ReadonlyArray<{ id: string }>) => {
    if (files.length === 0) return
    let reached = 0
    const progress = (done: number) => {
      reached = done
      setPercent(done)
    }
    setError(null)
    progress(0)
    try {
      const { data } = await call('post', '/import/text', {}, { files: files.map(({ id }) => id) })
      if (typeof data !== 'string') throw new Error('no text')
      const { ics, skipped } = data.includes('BEGIN:VCALENDAR') ? { ics: data, skipped: 0 } : icsOfCsv(data, displayZone)
      const done = await calendarsApi.importFile(calendar.id, ics, progress)
      const more = ([['updated', done.updated], ['skipped', done.skipped + skipped]] as const).filter(([, n]) => n > 0).map(([what, n]) => t(`cal.import.${what}`, { n }))
      tell([t('cal.import.added', { n: done.added }), ...more].join(', '))
      onClose()
    } catch {
      setError(reached > 0 ? t('cal.import.stopped', { percent: reached }) : t('cal.import.failed'))
      setPercent(null)
    }
    onDone()
  }
  return (
    <Dialog open title={t('cal.import')} description={calendar.name.slice(0, 500)} onClose={onClose}>
      <Stack gap={3}>
        <FileField label={t('cal.import')} accept={ACCEPTED} disabled={percent !== null} {...(error ? { error } : {})} onChange={(files) => void take(files)} />
        {percent === null ? null : (
          <>
            <ProgressBar label={t('cal.import.running', { percent })} value={percent} />
            <Text tone="muted" size="small">{t('cal.import.running', { percent })}</Text>
          </>
        )}
        <Row align="end">
          <Button onPress={onClose}>{t('cal.close')}</Button>
        </Row>
      </Stack>
    </Dialog>
  )
}
