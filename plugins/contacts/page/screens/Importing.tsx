import { AppHeader, Button, List, ListItem, ProgressBar, Row, Section, Text, useT, useVisit } from '@a-cloud/ui'
import { Frame } from '../shared/Frame.tsx'
import { useAct } from '../shared/act.ts'
import { count, fill, type Texts } from '../shared/format.ts'
import { listPath } from '../shared/paths.ts'
import { useSteps } from '../shared/steps.ts'
import type { FrameData } from '../shared/types.ts'

type Report = { id: number; name: string; book: string; label: string; place: number; total: number; created: number; skipped: number; failed: string[]; step: string; done: boolean }
export type ImportingData = { frame: FrameData; report: Report }

const SHOWN = 100

function failure(t: Texts, text: string) {
  const [place = '', reason = ''] = text.split(':', 2)
  return { title: fill(t('import.entry'), { n: place }), description: t(`import.why.${reason}`) }
}

export function Importing({ frame, report }: ImportingData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const { stopped, again } = useSteps(`/import/${report.id}/next`, report.place, report.done)
  return (
    <Frame title={t('import')} frame={frame} at="exchange" act={act} here={`/import/${report.id}`} readable>
      <AppHeader title={fill(t('import.title'), { name: report.name })} />
      {report.done ? null : (
        <Section title={t(stopped ? 'import.stopped' : 'import.running')} hint={t('import.leave')}>
          <ProgressBar label={t('import.running')} value={report.total === 0 ? 0 : report.place / report.total} />
          <Text tone="muted">{fill(t('import.place'), { place: count(t, report.place), total: count(t, report.total) })}</Text>
          {stopped ? (
            <Row>
              <Button onPress={again}>{t('import.go')}</Button>
            </Row>
          ) : null}
        </Section>
      )}
      {report.done ? (
        <Section title={fill(t(report.created === 1 ? 'import.done.one' : 'import.done'), { n: count(t, report.created) })}>
          {report.skipped > 0 ? <Text>{fill(t('import.skipped'), { n: count(t, report.skipped) })}</Text> : null}
          <Row gap={2} wrap>
            <Button variant="filled" onPress={() => void visit('get', listPath({ label: report.label }))}>
              {t('import.show')}
            </Button>
            <Button onPress={() => void visit('get', '/merge')}>{t('import.merge')}</Button>
          </Row>
        </Section>
      ) : null}
      {report.failed.length > 0 ? (
        <Section title={fill(t('import.failed'), { n: count(t, report.failed.length) })}>
          <List label={t('import.failed')}>
            {report.failed.slice(0, SHOWN).map((text) => (
              <ListItem key={text} {...failure(t, text)} />
            ))}
          </List>
        </Section>
      ) : null}
    </Frame>
  )
}
