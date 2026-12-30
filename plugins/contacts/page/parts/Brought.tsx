import { Button, List, ListItem, Row, Section, Text, useFormat, useT, useVisit, type Format } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import type { Texts } from '../shared/format.ts'
import { listPath, withQuery } from '../shared/paths.ts'
import type { Outcome, Report } from '../shared/types.ts'

const SHOWN = 100

function failure(t: Texts, { fill }: Format, text: string) {
  const [place = '', reason = ''] = text.split(':', 2)
  return { title: fill('import.entry', { n: place }), description: t(`import.why.${reason}`) }
}

export function Failed({ report }: { report: Report }) {
  const t = useT()
  const format = useFormat()
  if (report.failed.length === 0) return null
  return (
    <Section title={format.many('import.failed', report.failed.length)}>
      <List label={format.many('import.failed', report.failed.length)}>
        {report.failed.slice(0, SHOWN).map((text) => (
          <ListItem key={text} {...failure(t, format, text)} />
        ))}
      </List>
    </Section>
  )
}

export function Brought({ report, act }: { report: Report; act: Act }) {
  const t = useT()
  const { count, fill, many } = useFormat()
  const visit = useVisit()
  if (report.undone) return <Section title={t('import.undone')} hint={t('import.undone.hint')} />
  const undo = async () => {
    const done = await act.tell<Outcome>('/undo', { step: report.step }, ({ skipped }) => (skipped > 0 ? fill('undo.some', { n: skipped }) : t('undo.done')))
    if (done) await visit('get', `/import/${report.id}`)
  }
  return (
    <Section title={many('import.done', report.created)}>
      {report.skipped > 0 ? <Text>{fill('import.skipped', { n: count(report.skipped) })}</Text> : null}
      {report.alike > 0 ? <Text>{many('import.alike', report.alike)}</Text> : null}
      <Row gap={2} wrap>
        <Button variant="filled" onPress={() => void visit('get', listPath({ label: report.label }))}>
          {t('import.show')}
        </Button>
        {report.alike > 0 ? <Button onPress={() => void visit('get', withQuery('/merge', { of: report.step }))}>{t('import.merge')}</Button> : null}
        {report.created > 0 ? (
          <Button variant="text" disabled={act.busy} onPress={() => void undo()}>
            {t('import.undo')}
          </Button>
        ) : null}
      </Row>
    </Section>
  )
}
