import { AppHeader, Button, Dialog, Icon, Menu, Row, Spacer, Stack, Text, useRef, useState, useT, useVisit, type Doc } from '@a-cloud/ui'
import { PagePicker } from '../dialogs/PagePicker.tsx'
import { Canvas } from '../page/Canvas.tsx'
import { Crumbs } from '../page/Header.tsx'
import { PublishNote } from '../page/PublishNote.tsx'
import { Templates } from '../page/Templates.tsx'
import { useAct } from '../shared/act.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { append, childrenBlock, isBlank, pageLink } from '../shared/doc.ts'
import { useDraft } from '../shared/draft.ts'
import { fill, moment, when } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import type { FrameData, Picture } from '../shared/types.ts'

export type EditData = {
  frame: FrameData
  id: number
  draft: { title: string; doc: Doc | null; base: number; version: number; saved_at: string | null }
  published: boolean
  images: Picture[]
  others: { person: string; updated_at: string }[]
}

const STILL_HERE = 1000

function Conflict({ busy, onPublish, onLook }: { busy: boolean; onPublish: () => void; onLook: () => void }) {
  const t = useT()
  return (
    <Stack gap={2}>
      <Row gap={2}>
        <Icon icon="flag" label={t('publish.conflict.title')} signal="amber" />
        <Text>{t('publish.conflict')}</Text>
      </Row>
      <Row gap={2}>
        <Button onPress={onLook}>{t('publish.look')}</Button>
        <Button variant="danger" disabled={busy} onPress={onPublish}>
          {t('publish.overwrite')}
        </Button>
      </Row>
    </Stack>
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

export function EditPage({ frame, id, draft, published, images, others }: EditData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const [conflict, setConflict] = useState(draft.base < draft.version)
  const [asking, setAsking] = useState<'discard' | 'link' | 'note' | null>(null)
  const text = useDraft(id, draft)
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
    if (Object.keys(errors).length > 0) {
      setAsking(null)
      text.resume()
    } else setTimeout(text.resume, STILL_HERE)
  }
  const discard = () => {
    text.stop()
    void act.run('delete', `/pages/${id}/draft`)
  }
  const empty = !published && text.title === '' && isBlank(text.doc)
  const close = async () => {
    if (empty) discard()
    else if (await text.flush()) void visit('get', `/pages/${id}`)
  }
  const choose = (entry: string) => {
    if (entry === 'children') text.change({ doc: append(text.doc, childrenBlock(t('children'))) })
    if (entry === 'link' || entry === 'discard' || entry === 'note') setAsking(entry)
    if (entry === 'save') void text.flush()
  }
  const status = text.status === 'saved' && text.savedAt ? fill(t('edit.saved'), { when: moment(t, text.savedAt) }) : t(`edit.${text.status}`)
  return (
    <Frame title={fill(t('edit.heading'), { title: text.title || t('untitled') })} frame={frame} at="page" act={act}>
      <AppHeader title={t('edit.title')}>
        <Button variant="filled" disabled={text.title.trim() === ''} onPress={() => void publish(draft.base)}>
          {t('publish')}
        </Button>
        <Menu label={t('page.more')} icon="more" items={entries(t, published, text.title.trim() !== '')} onChoose={choose} />
      </AppHeader>
      <Row gap={2} wrap>
        <Crumbs crumbs={frame.crumbs} />
        <Spacer />
        <Text tone={text.status === 'failed' ? 'danger' : 'muted'} size="small">
          {text.status === 'failed' && text.reason !== '' ? text.reason : status}
        </Text>
        <Button variant="text" onPress={() => void close()}>
          {t('close')}
        </Button>
      </Row>
      {asking === 'discard' ? <Confirm question={t(published ? 'edit.discard.sure' : 'edit.cancelNew.sure')} action={t(published ? 'edit.discard' : 'edit.cancelNew')} busy={act.busy} onConfirm={discard} onCancel={() => setAsking(null)} /> : null}
      {conflict ? <Conflict busy={act.busy} onPublish={() => void publish(draft.version)} onLook={() => void visit('get', `/pages/${id}/history?from=${draft.base || 1}&to=${draft.version}`)} /> : null}
      <Stack gap={6} aside>
        <Canvas title={text.title} doc={text.doc} images={images} onChange={text.change} onFile={text.add} />
        <Stack gap={4}>
          {empty && frame.space ? <Templates page={id} space={frame.space.key} onUse={(loaded) => text.change({ title: loaded.title, doc: loaded.doc })} /> : null}
          {isBlank(text.doc) ? (
            <Text tone="muted" size="small">
              {t('edit.placeholder')}
            </Text>
          ) : null}
          {others.map((other) => (
            <Text key={other.person} tone="muted" size="small">
              {fill(t('edit.other'), { name: other.person, when: when(t, other.updated_at) })}
            </Text>
          ))}
        </Stack>
      </Stack>
      {asking === 'note' ? <PublishNote busy={act.busy} onPublish={(summary, notify) => void publish(draft.base, summary, notify)} onClose={() => setAsking(null)} /> : null}
      {asking === 'link' ? (
        <Dialog title={t('insert.link')} open onClose={() => setAsking(null)}>
          <PagePicker
            label={t('move.search')}
            without={id}
            onPick={(page) => {
              text.change({ doc: append(text.doc, pageLink(page.id, page.title)) })
              setAsking(null)
            }}
          />
        </Dialog>
      ) : null}
    </Frame>
  )
}
