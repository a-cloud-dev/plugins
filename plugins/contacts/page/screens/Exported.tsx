import { AppHeader, Button, FileLink, ProgressBar, Row, Section, Text, useT } from '@a-cloud/ui'
import { Frame } from '../shared/Frame.tsx'
import { useAct } from '../shared/act.ts'
import { count, fill } from '../shared/format.ts'
import { useSteps } from '../shared/steps.ts'
import type { FrameData } from '../shared/types.ts'

type State = { id: number; format: string; place: number; total: number; count: number; done: boolean }
export type ExportedData = { frame: FrameData; state: State }

export function Exported({ frame, state }: ExportedData) {
  const t = useT()
  const act = useAct()
  const { stopped, again } = useSteps(`/export/${state.id}/next`, state.place, state.done)
  return (
    <Frame title={t('export')} frame={frame} at="exchange" act={act} here={`/export/${state.id}`} readable>
      <AppHeader title={t('export')} />
      {state.done ? (
        <Section title={fill(t(state.count === 1 ? 'export.done.one' : 'export.done'), { n: count(t, state.count) })} hint={t(`format.${state.format}`)}>
          <Row>
            <FileLink label={t('export.download')} file="export" />
          </Row>
          <Text tone="muted">{t('export.fresh')}</Text>
        </Section>
      ) : (
        <Section title={t(stopped ? 'export.stopped' : 'export.running')} hint={t(`format.${state.format}`)}>
          <ProgressBar label={t('export.running')} value={state.place / state.total} />
          <Text tone="muted">{fill(t('export.place'), { place: count(t, state.place), total: count(t, state.total) })}</Text>
          {stopped ? (
            <Row>
              <Button onPress={again}>{t('export.go')}</Button>
            </Row>
          ) : null}
        </Section>
      )}
    </Frame>
  )
}
