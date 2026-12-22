import { AppHeader, Button, Dialog, Icon, Menu, RichText, Row, Spacer, Stack, Switch, Text, TextField, useEffect, useRef, useState, useT, useVisit, type Doc } from '@a-cloud/ui'
import { PagePicker } from '../dialogs/PagePicker.tsx'
import { Crumbs } from '../page/Header.tsx'
import { useAct } from '../shared/act.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { append, childrenBlock, pageLink } from '../shared/doc.ts'
import { useDraft } from '../shared/draft.ts'
import { fill, moment, when } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { useMentions } from '../shared/people.ts'
import type { FrameData, Picture } from '../shared/types.ts'

export type EditData = {
  frame: FrameData
  id: number
  draft: { title: string; doc: Doc | null; base: number; version: number; saved_at: string | null }
  published: boolean
  images: Picture[]
  others: { person: string; updated_at: string }[]
}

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

export function EditPage({ frame, id, draft, published, images, others }: EditData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const mentions = useMentions()
  const [summary, setSummary] = useState('')
  const [notify, setNotify] = useState(true)
  const [expected, setExpected] = useState(draft.base)
  const [conflict, setConflict] = useState(draft.base < draft.version)
  const [asking, setAsking] = useState<'discard' | 'link' | null>(null)
  const text = useDraft(id, draft)
  const sending = useRef(false)
  const publish = async (onto: number) => {
    if (sending.current) return
    sending.current = true
    const input = { title: text.title, doc: text.doc, expected: onto, summary, quiet: !notify }
    const errors = await visit('post', `/pages/${id}/publish`, input, { files: text.stop() })
    sending.current = false
    const { version, ...other } = errors
    if (version !== undefined) setConflict(true)
    const [failure] = Object.values(other)
    if (failure !== undefined) act.say(failure)
    if (Object.keys(errors).length > 0) text.resume()
  }
  const close = async () => {
    if (await text.flush()) void visit('get', `/pages/${id}`)
  }
  const choose = (entry: string) => {
    if (entry === 'children') text.change({ doc: append(text.doc, childrenBlock(t('children'))) })
    if (entry === 'link' || entry === 'discard') setAsking(entry)
    if (entry === 'save') void text.flush()
  }
  useEffect(() => {
    if (draft.version > draft.base) setExpected(draft.base)
  }, [draft.version])
  const status = text.status === 'saved' && text.savedAt ? fill(t('edit.saved'), { when: moment(t, text.savedAt) }) : t(`edit.${text.status}`)
  return (
    <Frame title={fill(t('edit.heading'), { title: text.title || t('untitled') })} frame={frame} at="page" act={act} quiet>
      <AppHeader title={t('edit.title')}>
        <Menu
          label={t('page.more')}
          icon="more"
          items={[
            { id: 'children', label: t('insert.children'), icon: 'list' },
            { id: 'link', label: t('insert.link'), icon: 'link' },
            { id: 'save', label: t('edit.saveDraft'), icon: 'check', separator: true },
            { id: 'discard', label: t(published ? 'edit.discard' : 'edit.cancelNew'), icon: 'trash', danger: true, separator: true },
          ]}
          onChoose={choose}
        />
        <Button onPress={() => void close()}>{t('close')}</Button>
        <Button variant="filled" disabled={text.title.trim() === ''} onPress={() => void publish(expected)}>
          {t(published ? 'publish' : 'publish.first')}
        </Button>
      </AppHeader>
      <Row gap={2} wrap>
        <Crumbs crumbs={frame.crumbs} />
        <Spacer />
        <Text tone={text.status === 'failed' ? 'danger' : 'muted'} size="small">
          {text.status === 'failed' && text.reason !== '' ? text.reason : status}
        </Text>
      </Row>
      {asking === 'discard' ? (
        <Confirm question={t(published ? 'edit.discard.sure' : 'edit.cancelNew.sure')} action={t(published ? 'edit.discard' : 'edit.cancelNew')} busy={act.busy} onConfirm={() => { text.stop(); void act.run('delete', `/pages/${id}/draft`) }} onCancel={() => setAsking(null)} />
      ) : null}
      {conflict ? <Conflict busy={act.busy} onPublish={() => void publish(draft.version)} onLook={() => void visit('get', `/pages/${id}/history?from=${draft.base || 1}&to=${draft.version}`)} /> : null}
      {others.map((other) => (
        <Text key={other.person} tone="muted">
          {fill(t('edit.other'), { name: other.person, when: when(t, other.updated_at) })}
        </Text>
      ))}
      <TextField label={t('page.title')} placeholder={t('page.title.placeholder')} maxLength={250} value={text.title} autoFocus={text.title === ''} onChange={(title) => text.change({ title })} />
      <RichText label={t('edit.canvas')} value={text.doc} placeholder={t('edit.placeholder')} images={images} found={mentions.found} onChange={(doc) => text.change({ doc })} onSearch={mentions.onSearch} onUpload={({ id: file }) => text.add(file)} />
      {published ? (
        <Row gap={3} wrap>
          <TextField label={t('publish.summary')} hint={t('publish.summary.help')} maxLength={250} value={summary} onChange={setSummary} />
          <Spacer />
          <Switch label={t('publish.notify')} checked={notify} onChange={setNotify} />
        </Row>
      ) : null}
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
