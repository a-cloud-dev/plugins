import { Button, Dialog, FileField, ProgressBar, Row, Stack, Text, useCall, useRef, useState } from '@a-cloud/ui'
import { bring, LARGEST_IMPORT, REASONS } from '@/data/bring'
import { UnreadableCsv } from '@/data/csv'
import type { CalendarInfo } from '@/engine/model'
import type { ImportResult } from '@/host/api'
import { useEnv } from '@/state/env'

type Props = { calendar: CalendarInfo; tell: (message: string) => void; onDone: () => void; onClose: () => void }
type Upload = { id: string; size: number }

const ACCEPTED = '.ics,.csv,text/calendar,text/csv'

export function Import({ calendar, tell, onDone, onClose }: Props) {
  const { t, displayZone } = useEnv()
  const call = useCall()
  const isClosed = useRef(false)
  const [share, setShare] = useState<number | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [result, setResult] = useState<ImportResult | null>(null)
  const percent = Math.floor((share ?? 0) * 100)
  const summary = ({ added, updated }: ImportResult) => [t('cal.import.added', { n: added }), ...(updated > 0 ? [t('cal.import.updated', { n: updated })] : [])].join(', ')
  const fail = (message: string) => (isClosed.current ? tell(message) : setError(message))
  const run = async (file: string) => {
    let reached = 0
    const onShare = (next: number) => {
      reached = next
      setShare(next)
    }
    const ask = async (path: string, body: object) => (await call('post', path, body, { files: [file] })).data
    onShare(0)
    try {
      const { sum, isWhole } = await bring({ calendar: calendar.id, zone: displayZone, ask, onShare, isStopped: () => isClosed.current })
      if (!isWhole) tell(t('cal.import.halted'))
      else if (sum.added + sum.updated + sum.skipped === 0) fail(t('cal.import.empty'))
      else if (isClosed.current) tell(summary(sum))
      else if (sum.skipped > 0) setResult(sum)
      else {
        tell(summary(sum))
        onClose()
      }
    } catch (reason) {
      fail(reason instanceof UnreadableCsv ? t('cal.import.empty') : reached > 0 ? t('cal.import.stopped', { percent: Math.floor(reached * 100) }) : t('cal.import.failed'))
    }
    setShare(null)
    onDone()
  }
  const close = () => {
    isClosed.current = true
    onClose()
  }
  const take = ([file]: readonly Upload[]) => {
    if (!file) return share === null ? undefined : close()
    setResult(null)
    setError(file.size > LARGEST_IMPORT ? t('cal.import.tooLarge') : null)
    if (file.size <= LARGEST_IMPORT) void run(file.id)
  }
  return (
    <Dialog open title={t('cal.import')} description={t('cal.import.into', { calendar: calendar.name.slice(0, 480) })} onClose={close}>
      <Stack gap={3}>
        {result ? null : <FileField label={t('cal.import.file')} accept={ACCEPTED} disabled={share !== null} {...(error ? { error } : {})} onChange={take} />}
        {share === null ? null : (
          <>
            <ProgressBar label={t('cal.import.running', { percent })} value={share} />
            <Text tone="muted" size="small">{t('cal.import.running', { percent })}</Text>
          </>
        )}
        {result ? (
          <>
            <Text>{summary(result)}</Text>
            <Text>{t('cal.import.skipped', { n: result.skipped })}</Text>
            {REASONS.filter((reason) => result.why[reason] > 0).map((reason) => (
              <Text key={reason} tone="muted" size="small">{t(`cal.import.why.${reason}`, { n: result.why[reason] })}</Text>
            ))}
          </>
        ) : null}
        <Row align="end">
          <Button onPress={close}>{t(share === null ? 'cal.close' : 'cal.cancel')}</Button>
        </Row>
      </Stack>
    </Dialog>
  )
}
