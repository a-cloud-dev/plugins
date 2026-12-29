import { Button, Callout, Dialog, ProgressBar, Row, Spacer, Stack, Text } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { post } from './generated.ts'
import { ImportNotes, type Note } from './import-notes.tsx'
import { useAmount, usePlural, useText } from './model.ts'

export type ImportRun = { id: number; name: string; state: 'running' | 'stopped' | 'failed' | 'done'; reason: string; done: number; total: number; created: number; known: number; failed: Note[]; notes: Note[] }

const TITLES = { running: 'prj.import.isRunning', stopped: 'prj.import.isStopped', failed: 'prj.import.isStopped', done: 'prj.import.isDone' } as const
const TONES = { running: 'info', stopped: 'warning', failed: 'warning', done: 'success' } as const

const rowsOf = (notes: Note[]) => notes.reduce((all, { n = 0 }) => all + n + 1, 0)

function Progress({ run }: { run: ImportRun }) {
  const t = useText()
  const count = useAmount()
  const label = t('prj.import.running', { done: count(run.done), total: count(run.total) })
  return (
    <Stack gap={1}>
      <Text>{label}</Text>
      <ProgressBar value={run.total === 0 ? 0 : run.done / run.total} label={label} />
    </Stack>
  )
}

function Counts({ run }: { run: ImportRun }) {
  const plural = usePlural()
  const skipped = rowsOf(run.failed)
  return (
    <Stack gap={1}>
      <Text>{plural('prj.import.done', run.created)}</Text>
      {run.known > 0 ? <Text>{plural('prj.import.known', run.known)}</Text> : null}
      {skipped > 0 ? <Text>{plural('prj.import.failed', skipped)}</Text> : null}
    </Stack>
  )
}

export function ImportBar({ run, onShow }: { run: ImportRun; onShow: () => void }) {
  const t = useText()
  const plural = usePlural()
  return (
    <Callout tone={TONES[run.state]} title={t(TITLES[run.state], { name: run.name })}>
      <Row gap={3}>
        {run.state === 'done' ? <Text>{plural('prj.import.done', run.created)}</Text> : <Progress run={run} />}
        <Spacer />
        <Button onPress={onShow}>{t('prj.import.show')}</Button>
      </Row>
    </Callout>
  )
}

export function ImportRunDialog({ run, projectKey, back, onClose }: { run: ImportRun; projectKey: string; back: string; onClose: () => void }) {
  const t = useText()
  const { act, error } = useAct()
  const { state } = run
  const send = (word: 'stop' | 'resume' | 'close') => act('post', post(`/${projectKey}/import/${run.id}`), { word, back })
  const close = () => {
    if (state === 'done') void send('close')
    onClose()
  }
  return (
    <Dialog title={t(TITLES[state], { name: run.name })} open onClose={close}>
      <Stack gap={4}>
        {error ? <Callout tone="danger">{error}</Callout> : null}
        {state === 'failed' ? <Text>{run.reason}</Text> : null}
        {state === 'done' ? null : <Progress run={run} />}
        {state === 'running' ? <Text>{t('prj.import.goesOn')}</Text> : <Counts run={run} />}
        {state === 'stopped' || state === 'failed' ? <Text tone="muted">{t('prj.import.rest')}</Text> : null}
        <ImportNotes title={t('prj.import.skipped')} notes={state === 'running' ? [] : run.failed} />
        <ImportNotes title={t('prj.import.notes')} notes={state === 'running' ? [] : run.notes} />
        <Row gap={2} align="end">
          {state === 'running' ? <Button variant="text" onPress={() => void send('stop')}>{t('prj.import.stop')}</Button> : null}
          {state === 'stopped' || state === 'failed' ? <Button variant="text" onPress={() => { void send('close'); onClose() }}>{t('prj.import.leave')}</Button> : null}
          {state === 'stopped' || state === 'failed' ? <Button variant="filled" onPress={() => void send('resume')}>{t('prj.import.resume')}</Button> : <Button variant="filled" onPress={close}>{t('prj.close')}</Button>}
        </Row>
      </Stack>
    </Dialog>
  )
}
