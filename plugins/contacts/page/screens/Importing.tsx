import { Button, ProgressBar, Row, Section, Text, useFormat, useT } from '@a-cloud/ui'
import { Brought, Failed } from '../parts/Brought.tsx'
import { Look } from '../parts/Look.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useAct } from '../shared/act.ts'
import { useSteps } from '../shared/steps.ts'
import type { FrameData, Report } from '../shared/types.ts'

function Running({ report }: { report: Report }) {
  const t = useT()
  const { count, fill } = useFormat()
  const { stopped, again } = useSteps(`/import/${report.id}/next`, report.place, report.done)
  return (
    <Section title={t(stopped ? 'import.stopped' : 'import.running')} hint={t('import.leave')}>
      <ProgressBar label={t('import.running')} value={report.total === 0 ? 0 : report.place / report.total} />
      <Text tone="muted">{fill('import.place', { place: count(report.place), total: count(report.total) })}</Text>
      {stopped ? (
        <Row>
          <Button onPress={again}>{t('import.go')}</Button>
        </Row>
      ) : null}
    </Section>
  )
}

export function Importing({ frame, report }: { frame: FrameData; report: Report }) {
  const t = useT()
  const { fill } = useFormat()
  const act = useAct()
  const body = !report.begun ? <Look key={report.id} frame={frame} report={report} act={act} /> : report.done ? <Brought report={report} act={act} /> : <Running report={report} />
  return (
    <Frame title={t('import')} heading={fill('import.title', { name: report.name })} frame={frame} at="exchange" act={act} here={`/import/${report.id}`} readable={report.begun}>
      {body}
      <Failed report={report} />
    </Frame>
  )
}
