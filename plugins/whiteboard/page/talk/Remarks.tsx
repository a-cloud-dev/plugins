import { Button, Comment, Reactions, RichText, Row, SidePanel, Stack, Text, ToggleChip, useFormat, useState, useT, type Doc } from '@a-cloud/ui'
import { post, put, remove, type Shown } from '../generated.ts'
import { docOf, type Talk } from './talk.ts'
import { Write } from './Write.tsx'

type Props = { file: string; remarks: Shown[]; older: boolean; talk: Talk; writes: boolean; onGo: (thread: number) => void }
type Common = Props & { remark: Shown }
type Made = { id: number; missed: boolean }
type Inside = Parameters<typeof Comment>[0]['children']

const NOWHERE = { x: 0, y: 0, thing: null, across: 0, down: 0 }

function One({ remark, talk, writes, onGo, children }: Common & { children?: Inside }) {
  const t = useT()
  const { act } = talk
  const [isEdited, setEdited] = useState(false)
  const { id, parent, done, mine } = remark
  const drop = async () => {
    if (await act.run('delete', remove(`/remarks/${id}`))) talk.offer(t('talk.deleted'), () => void act.run('post', post(`/remarks/${id}/back`)))
  }
  const actions = [
    ...(parent === null ? [{ id: 'go', icon: 'pin' as const, label: t('talk.go') }] : []),
    ...(parent === null && (mine || writes) ? [{ id: 'done', icon: 'check' as const, label: t(done ? 'talk.again' : 'talk.done'), pressed: done }] : []),
    ...(mine ? [{ id: 'edit', icon: 'edit' as const, label: t('talk.edit') }] : []),
    ...(mine || writes ? [{ id: 'delete', icon: 'trash' as const, label: t('talk.delete'), danger: true }] : []),
  ]
  const choose = (action: string) => {
    if (action === 'go') onGo(id)
    if (action === 'done') void act.run('put', put(`/remarks/${id}/done`), { done: !done })
    if (action === 'edit') setEdited(true)
    if (action === 'delete') void drop()
  }
  const save = async (body: Doc) => {
    const isSaved = await act.run('put', put(`/remarks/${id}`), { body })
    if (isSaved) setEdited(false)
    return isSaved
  }
  return (
    <Comment author={remark.author ?? t('talk.gone')} at={remark.created_at} edited={remark.edited} current={id === talk.thread} actions={actions} onAction={choose}>
      {isEdited ? <Write id={`edit ${id}`} label={t('talk.edit')} send={t('talk.save')} talk={talk} value={docOf(remark.body)} isWanted onSend={save} onCancel={() => setEdited(false)} /> : <RichText readOnly label={t('talk')} value={docOf(remark.body) ?? null} />}
      <Reactions given={remark.reactions} onReact={(reaction) => void act.run('put', put(`/remarks/${id}/reaction`), reaction)} />
      {children}
    </Comment>
  )
}

function useSending({ file, talk }: Pick<Props, 'file' | 'talk'>) {
  const t = useT()
  return async (body: Doc, parent: number | null): Promise<boolean> => {
    const spot = talk.spot ?? NOWHERE
    const made = await talk.act.ask<Made>('post', post(`/edit/${file}/remarks`), { body, parent, spot })
    if (!made) return false
    if (made.missed) talk.act.say(t('talk.missed'))
    talk.show(parent ?? made.id)
    return true
  }
}

function Thread(common: Common & { answers: Shown[] }) {
  const { remark, answers, talk } = common
  const t = useT()
  const sending = useSending(common)
  const [isAnswering, setAnswering] = useState(false)
  const id = `answer ${remark.id}`
  const isOpen = isAnswering || talk.drafts[id] !== undefined || (talk.thread === remark.id && !remark.done)
  return (
    <One {...common}>
      {answers.map((answer) => (
        <One key={answer.id} {...common} remark={answer} />
      ))}
      {isOpen ? (
        <Write id={id} label={t('talk.answer')} send={t('talk.send')} talk={talk} isWanted={isAnswering} onSend={(body) => sending(body, remark.id)} onCancel={() => setAnswering(false)} />
      ) : remark.done ? null : (
        <Row>
          <Button variant="quiet" onPress={() => setAnswering(true)}>
            {t('talk.answer')}
          </Button>
        </Row>
      )}
    </One>
  )
}

export function Remarks(props: Props) {
  const { remarks, older, talk } = props
  const t = useT()
  const { fill } = useFormat()
  const sending = useSending(props)
  const [showsDone, setShowsDone] = useState(false)
  const threads = remarks.filter(({ parent }) => parent === null)
  const done = threads.filter((one) => one.done)
  const listed = threads.filter((one) => one.done === showsDone || one.id === talk.thread).toReversed()
  const shown = [...listed.filter(({ id }) => id === talk.thread), ...listed.filter(({ id }) => id !== talk.thread)]
  return (
    <SidePanel label={t('talk')} linked={talk.thread !== null} onClose={talk.close}>
      {done.length > 0 ? (
        <Row>
          <ToggleChip label={fill('talk.finished', { n: done.length })} pressed={showsDone} onChange={setShowsDone} />
        </Row>
      ) : null}
      {talk.spot ? <Write id="new" label={t('talk.new')} send={t('talk.send')} talk={talk} isWanted onSend={(body) => sending(body, null)} onCancel={() => talk.begin(null)} /> : null}
      {shown.length === 0 && !talk.spot ? <Text tone="muted">{t('talk.empty')}</Text> : null}
      <Stack gap={6}>
        {shown.map((remark) => (
          <Thread key={remark.id} {...props} remark={remark} answers={remarks.filter(({ parent }) => parent === remark.id)} />
        ))}
      </Stack>
      {older ? <Text tone="muted">{t('talk.older')}</Text> : null}
    </SidePanel>
  )
}
