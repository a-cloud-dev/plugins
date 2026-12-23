import { AppHeader, Button, Callout, Dialog, Icon, IconButton, Menu, Row, Spacer, StatusChip, Text, useRef, useState, useT, useVisit, type Doc, type IconName, type Signal } from '@a-cloud/ui'
import { PagePicker } from '../dialogs/PagePicker.tsx'
import { StatusPick } from '../dialogs/StatusPick.tsx'
import { Canvas } from '../page/Canvas.tsx'
import { PublishNote } from '../page/PublishNote.tsx'
import { StatusLine } from '../page/StatusLine.tsx'
import { Templates } from '../page/Templates.tsx'
import { useAct, type Act } from '../shared/act.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { append, childrenBlock, isBlank, pageLink } from '../shared/doc.ts'
import { useDraft } from '../shared/draft.ts'
import { fill, moment, when } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { headOf, Path } from '../shared/Path.tsx'
import type { FoundPage, FrameData, Picture, Status } from '../shared/types.ts'

export type EditData = {
  frame: FrameData
  id: number
  draft: { title: string; doc: Doc | null; base: number; version: number; saved_at: string | null; publish_at: string | null }
  published: boolean
  status: Status | null
  images: Picture[]
  others: { person: string; updated_at: string }[]
}

const STILL_HERE = 1000

function Conflict({ busy, onPublish, onLook }: { busy: boolean; onPublish: () => void; onLook: () => void }) {
  const t = useT()
  return (
    <Callout tone="warning" title={t('publish.conflict.title')}>
      <Text>{t('publish.conflict')}</Text>
      <Row gap={2}>
        <Button onPress={onLook}>{t('publish.look')}</Button>
        <Button variant="danger" disabled={busy} onPress={onPublish}>
          {t('publish.overwrite')}
        </Button>
      </Row>
    </Callout>
  )
}

function entries(t: (key: string) => string, published: boolean, titled: boolean) {
  return [
    { id: 'note', label: t('publish.note'), icon: 'edit' as const, disabled: !titled },
    { id: 'children', label: t('insert.children'), icon: 'list' as const, separator: true },
    { id: 'link', label: t('insert.link'), icon: 'link' as const },
    { id: 'save', label: t('edit.saveDraft'), icon: 'check' as const, separator: true },
    { id: 'discard', label: t(published ? 'edit.discard' : 'edit.cancelNew'), icon: 'trash' as const, danger: true },
  ]
}

type Text = ReturnType<typeof useDraft>

function usePublish(id: number, text: Text, act: Act, behind: boolean) {
  const visit = useVisit()
  const [conflict, setConflict] = useState(behind)
  const sending = useRef(false)
  const publish = async (onto: number, summary = '', notify = true) => {
    if (sending.current) return
    sending.current = true
    const errors = await visit('post', `/pages/${id}/publish`, { title: text.title, doc: text.doc, expected: onto, summary, quiet: !notify }, { files: text.stop() })
    sending.current = false
    const { version, ...other } = errors
    if (version !== undefined) setConflict(true)
    const [failure] = Object.values(other)
    if (failure !== undefined) act.say(failure)
    if (Object.keys(errors).length > 0) text.resume()
    else setTimeout(text.resume, STILL_HERE)
  }
  return { conflict, publish }
}

const SIGNS: Record<Text['status'], { icon: IconName; signal: Signal }> = {
  fresh: { icon: 'edit', signal: 'gray' },
  unsaved: { icon: 'edit', signal: 'gray' },
  saving: { icon: 'clock', signal: 'gray' },
  saved: { icon: 'check', signal: 'green' },
  failed: { icon: 'flag', signal: 'red' },
}

function Saving({ text }: { text: Text }) {
  const t = useT()
  const words = text.status === 'failed' && text.reason !== '' ? text.reason : t(`edit.${text.status}`)
  const hint = text.savedAt === null ? words : fill(t('edit.savedAt'), { when: moment(t, text.savedAt) })
  return (
    <>
      <Icon icon={SIGNS[text.status].icon} label={hint} signal={SIGNS[text.status].signal} />
      <StatusChip label={words.slice(0, 100)} signal={SIGNS[text.status].signal} outlined />
    </>
  )
}

function LinkDialog({ id, onPick, onClose }: { id: number; onPick: (page: FoundPage) => void; onClose: () => void }) {
  const t = useT()
  return (
    <Dialog title={t('insert.link')} open onClose={onClose}>
      <PagePicker label={t('move.search')} without={id} onPick={onPick} />
    </Dialog>
  )
}

export function EditPage({ frame, id, draft, published, status, images, others }: EditData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const [asking, setAsking] = useState<'discard' | 'link' | 'note' | 'status' | null>(null)
  const text = useDraft(id, draft)
  const { conflict, publish } = usePublish(id, text, act, draft.base < draft.version)
  const plan = async (at: string, summary: string, notify: boolean) => {
    if (!(await text.flush())) return
    if (await act.run('put', `/pages/${id}/plan`, { at, summary, quiet: !notify })) setAsking(null)
  }
  const discard = async () => {
    text.stop()
    if (!(await act.run('delete', `/pages/${id}/draft`))) text.resume()
  }
  const titled = text.title.trim() !== ''
  const empty = !published && text.title === '' && isBlank(text.doc)
  const close = async () => {
    if (empty) await discard()
    else if (await text.flush()) void visit('get', `/pages/${id}`)
  }
  const link = (page: FoundPage) => {
    text.change({ doc: append(text.doc, pageLink(page.id, page.title)) })
    setAsking(null)
  }
  const choose = (entry: string) => {
    if (entry === 'children') text.change({ doc: append(text.doc, childrenBlock(t('children'))) })
    if (entry === 'link' || entry === 'discard' || entry === 'note') setAsking(entry)
    if (entry === 'save') void text.flush()
  }
  return (
    <Frame title={fill(t('edit.heading'), { title: text.title || t('untitled') })} frame={frame} at="page" act={act} typed={{ id, title: text.title }} readable>
      <AppHeader title={headOf(frame)}>
        <Path frame={frame} />
        <Spacer />
        <Saving text={text} />
        <IconButton icon="close" label={t('close')} onPress={() => void close()} />
        <Button variant="filled" disabled={!titled} onPress={() => void publish(draft.base)}>
          {t('publish')}
        </Button>
        <Menu label={t('page.more')} icon="more" items={entries(t, published, titled)} onChoose={choose} />
      </AppHeader>
      {asking === 'discard' ? <Confirm question={t(published ? 'edit.discard.sure' : 'edit.cancelNew.sure')} action={t(published ? 'edit.discard' : 'edit.cancelNew')} busy={act.busy} onConfirm={() => void discard()} onCancel={() => setAsking(null)} /> : null}
      {conflict ? <Conflict busy={act.busy} onPublish={() => void publish(draft.version)} onLook={() => void visit('get', `/pages/${id}/history?from=${draft.base || 1}&to=${draft.version}`)} /> : null}
      {draft.publish_at === null ? null : (
        <Callout tone="info" title={fill(t('plan.set'), { when: moment(t, draft.publish_at) })}>
          <Text>{t('plan.help')}</Text>
          <Button disabled={act.busy} onPress={() => void act.run('delete', `/pages/${id}/plan`)}>
            {t('plan.cancel')}
          </Button>
        </Callout>
      )}
      {others.map((other) => (
        <Text key={other.person} tone="muted" size="small">
          {fill(t('edit.other'), { name: other.person, when: when(t, other.updated_at) })}
        </Text>
      ))}
      {frame.space?.home === id ? null : (
        <Row gap={2}>
          <StatusLine status={status} onChange={() => setAsking('status')} />
        </Row>
      )}
      <Canvas title={text.title} emoji={frame.tree.find((node) => node.id === id)?.emoji ?? ''} doc={text.doc} images={images} onChange={text.change} onFile={text.add} />
      {empty && frame.space ? <Templates page={id} space={frame.space.key} onUse={(loaded) => text.change({ title: loaded.title, doc: loaded.doc })} /> : null}
      {asking === 'note' ? <PublishNote busy={act.busy} onPublish={(summary, notify) => void publish(draft.base, summary, notify).then(() => setAsking(null))} onPlan={(at, summary, notify) => void plan(at, summary, notify)} onClose={() => setAsking(null)} /> : null}
      {asking === 'status' ? <StatusPick page={{ id, status }} space={frame.space?.key ?? ''} act={act} onClose={() => setAsking(null)} /> : null}
      {asking === 'link' ? <LinkDialog id={id} onPick={link} onClose={() => setAsking(null)} /> : null}
    </Frame>
  )
}
