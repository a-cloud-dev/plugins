import { AppHeader, Button, Callout, Dialog, FileLink, List, ListItem, ProgressBar, Row, Section, Text, useFormat, useState, useT } from '@a-cloud/ui'
import { useAct } from '../shared/act.ts'
import { Frame } from '../shared/Frame.tsx'
import type { FrameData } from '../shared/types.ts'

type Problem = { kind: string; title: string; detail: string; page: number | null }
export type TransferData = {
  frame: FrameData
  id: number
  kind: string
  form: string
  title: string
  state: string
  total: number
  done: number
  problems: Problem[]
  files: { key: string; name: string; size: number }[]
  made: { id: number; title: string }[]
}

const EARLY: Record<string, number> = { reading: 2, scanning: 4, making: 7, gathering: 5, joining: 97, talking: 97 }

function Running({ kind, state, total, done }: TransferData) {
  const t = useT()
  const { fill, count } = useFormat()
  const share = EARLY[state] ?? 10 + Math.round((85 * done) / Math.max(total, 1))
  const step = fill(`transfer.state.${state}`, { done: count(done), total: count(total) })
  return (
    <Section title={t(kind === 'import' ? 'transfer.running.import' : 'transfer.running.export')} hint={t('transfer.leave')}>
      <ProgressBar label={step} value={share / 100} />
      <Text tone="muted">{step}</Text>
    </Section>
  )
}

function Notes({ problems }: { problems: Problem[] }) {
  const t = useT()
  const { fill } = useFormat()
  return (
    <Section title={t('transfer.notes')}>
      <List>
        {problems.map((one, at) => (
          <ListItem key={at} title={one.title} description={fill(`problem.${one.kind}`, { detail: one.detail })} to={one.page === null ? undefined : `/pages/${one.page}`} />
        ))}
      </List>
    </Section>
  )
}

function Brought({ data, onUndo }: { data: TransferData; onUndo?: () => void }) {
  const t = useT()
  const { many } = useFormat()
  const { made, done } = data
  if (made.length === 0) return null
  return (
    <Section title={many('transfer.done.import', done)}>
      <List>
        {made.map((page) => (
          <ListItem key={page.id} title={page.title || t('untitled')} to={`/pages/${page.id}`} leading={[{ kind: 'icon', icon: 'note', label: t('page') }]} />
        ))}
      </List>
      {onUndo ? (
        <Row>
          <Button onPress={onUndo}>{t('transfer.undo')}</Button>
        </Row>
      ) : null}
    </Section>
  )
}

export function Transfer(data: TransferData) {
  const { frame, id, kind, state, files } = data
  const t = useT()
  const { fill, size } = useFormat()
  const act = useAct()
  const [undoing, setUndoing] = useState(false)
  const title = fill(kind === 'import' ? 'transfer.import' : 'transfer.export', { title: data.title })
  const failed = state === 'failed'
  const [reason, ...rest] = data.problems
  const undo = () => void act.run('delete', `/transfers/${id}/pages`, undefined, { done: t('transfer.undone') }).then(() => setUndoing(false))
  return (
    <Frame title={title} frame={frame} at="page" act={act} readable>
      <AppHeader title={title} />
      {state === 'done' || failed ? null : <Running {...data} />}
      {failed && reason ? <Callout tone="danger" title={t('transfer.failed')}>{t(`problem.${reason.kind}`)}</Callout> : null}
      {files.length === 0 ? null : (
        <Section title={t('transfer.done.export')} hint={t('transfer.kept')}>
          {files.map((file) => (
            <FileLink key={file.key} label={`${file.name}, ${size(file.size)}`} file={file.key} />
          ))}
        </Section>
      )}
      <Dialog title={t('transfer.undo')} description={t('transfer.undo.sure')} open={undoing} confirm={{ label: t('transfer.undo'), danger: true, disabled: act.busy }} onConfirm={undo} onClose={() => setUndoing(false)} />
      <Brought data={data} onUndo={() => setUndoing(true)} />
      {(failed ? rest : data.problems).length === 0 ? null : <Notes problems={failed ? rest : data.problems} />}
      {frame.space ? (
        <List>
          <ListItem title={fill('transfer.back.pages', { space: frame.space.name })} to={`/spaces/${frame.space.key}/pages`} leading={[{ kind: 'icon', icon: 'note', label: t('page') }]} />
        </List>
      ) : null}
    </Frame>
  )
}
