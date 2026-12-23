import { AppHeader, Button, List, ListItem, Row, Section, useT, useVisit } from '@a-cloud/ui'
import { useAct } from '../shared/act.ts'
import { Archive } from '../shared/Archive.tsx'
import { fill, when } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import type { FrameData, TransferRow } from '../shared/types.ts'

export type ExportSpaceData = { frame: FrameData; recent: TransferRow[] }

const SIGNALS = { done: 'green', failed: 'red', running: 'blue' } as const

export function ExportSpace({ frame, recent }: ExportSpaceData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const { space } = frame
  if (!space) return null
  const path = `/spaces/${space.key}/export`
  const title = fill(t('export.title'), { title: space.name })
  const status = (state: string) => (state === 'done' || state === 'failed' ? state : 'running')
  return (
    <Frame title={title} frame={frame} at="page" act={act} readable>
      <AppHeader title={title} />
      <Archive title={t('export.archive')} path={path} act={act} />
      <Section title={t('export.one')} hint={t('export.one.hint')}>
        <Row>
          <Button onPress={() => void visit('get', `${path}/1`)}>{t('export.one.make')}</Button>
        </Row>
      </Section>
      {recent.length === 0 ? null : (
        <Section title={t('export.recent')}>
          <List>
            {recent.map((one) => (
              <ListItem
                key={one.id}
                title={one.title}
                description={t(one.kind === 'import' ? 'transfer.kind.import' : 'transfer.kind.export')}
                meta={when(t, one.created_at)}
                to={`/transfers/${one.id}`}
                trailing={[{ kind: 'chip', label: t(`transfer.status.${status(one.state)}`), signal: SIGNALS[status(one.state)] }]}
              />
            ))}
          </List>
        </Section>
      )}
    </Frame>
  )
}
