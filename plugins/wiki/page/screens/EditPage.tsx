import { AppHeader, Button, Callout, Dialog, Hotkey, IconButton, Menu, RichText, Row, Spacer, StatusChip, Text, useFormat, useNarrow, useState, useT, useVisit, type Format, type Signal } from '@a-cloud/ui'
import { StatusPick } from '../dialogs/StatusPick.tsx'
import { Canvas } from '../page/Canvas.tsx'
import { Newer } from '../page/Newer.tsx'
import { PublishNote } from '../page/PublishNote.tsx'
import { StatusLine } from '../page/StatusLine.tsx'
import { Templates } from '../page/Templates.tsx'
import { useAct, type Act } from '../shared/act.ts'
import { isBlank } from '../shared/doc.ts'
import type { EditData, Writing } from '../shared/editing.ts'
import { isToday, type Texts } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { useOwn } from '../shared/own.ts'
import { Path } from '../shared/Path.tsx'
import { useTogether } from '../shared/together.ts'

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

const SIGNS: Record<Writing['status'], Signal> = { fresh: 'gray', unsaved: 'gray', saving: 'gray', saved: 'green', failed: 'red' }

function Saving({ text }: { text: Writing }) {
  const t = useT()
  const { fill, when } = useFormat()
  const words = () => {
    if (text.status === 'failed' && text.reason !== '') return text.reason
    return text.status === 'saved' && text.savedAt !== null ? fill('edit.savedAt', { when: when(text.savedAt, isToday(text.savedAt) ? 'time' : 'datetime') }) : t(`edit.${text.status}`)
  }
  return <StatusChip label={words().slice(0, 100)} signal={SIGNS[text.status]} outlined />
}

function Planned({ at, busy, onCancel }: { at: string; busy: boolean; onCancel: () => void }) {
  const t = useT()
  const { fill, when } = useFormat()
  return (
    <Callout tone="info" title={fill('plan.set', { when: when(at, 'datetime') })}>
      <Text>{t('plan.help')}</Text>
      <Button disabled={busy} onPress={onCancel}>
        {t('plan.cancel')}
      </Button>
    </Callout>
  )
}

function Old({ draft, busy, onDelete }: { draft: NonNullable<EditData['old']>; busy: boolean; onDelete: () => void }) {
  const t = useT()
  const { fill, when } = useFormat()
  const [shown, setShown] = useState(false)
  return (
    <Callout tone="info" title={t('old.title')}>
      <Text>{fill('old.help', { when: when(draft.updated_at) })}</Text>
      <Row gap={2}>
        <Button onPress={() => setShown(true)}>{t('old.show')}</Button>
        <Button disabled={busy} onPress={onDelete}>
          {t('old.delete')}
        </Button>
      </Row>
      {shown ? (
        <Dialog title={draft.title || t('untitled')} open onClose={() => setShown(false)}>
          <RichText label={t('old.title')} value={draft.doc} readOnly />
        </Dialog>
      ) : null}
    </Callout>
  )
}

function State({ data, text, onStatus }: { data: EditData; text: Writing; onStatus: () => void }) {
  const { fill, when } = useFormat()
  return (
    <Row gap={2} wrap>
      <Saving text={text} />
      {data.frame.space?.home === data.id ? null : <StatusLine status={data.status} onChange={onStatus} />}
      {data.with.length === 0 ? null : (
        <Text tone="muted" size="small">
          {fill('together.with', { names: data.with.map((person) => person.name).join(', ') })}
        </Text>
      )}
      {data.others.map((other) => (
        <Text key={other.person} tone="muted" size="small">
          {fill('edit.other', { name: other.person, when: when(other.updated_at) })}
        </Text>
      ))}
    </Row>
  )
}

function entries(t: (key: string) => string, { published, room }: EditData, titled: boolean) {
  return [
    { id: 'note', label: t('publish.note'), icon: 'edit' as const, disabled: !titled },
    ...(room === null ? [{ id: 'save', label: t('edit.saveDraft'), icon: 'check' as const, separator: true }] : []),
    { id: 'discard', label: t(published ? 'edit.discard' : 'edit.cancelNew'), icon: 'trash' as const, danger: true },
  ]
}

function question(t: Texts, fill: Format['fill'], data: EditData): string {
  if (!data.published) return t('edit.cancelNew.sure')
  if (data.with.length === 0) return t('edit.discard.sure')
  return fill('together.discard.sure', { names: data.with.map((person) => person.name).join(', ') })
}

type Asked = 'discard' | 'note' | 'status' | null

function Asking({ data, text, act, asking, setAsking }: { data: EditData; text: Writing; act: Act; asking: Asked; setAsking: (next: Asked) => void }) {
  const t = useT()
  const { fill } = useFormat()
  const { id, frame, status, published } = data
  const close = () => setAsking(null)
  const plan = async (at: string, summary: string, notify: boolean) => {
    if ((await text.complete()) && (await act.run('put', `/pages/${id}/plan`, { at, summary, quiet: !notify }))) close()
    text.enter()
  }
  const drop = t(published ? 'edit.discard' : 'edit.cancelNew')
  if (asking === 'discard') return <Dialog title={drop} description={question(t, fill, data)} open confirm={{ label: drop, danger: true, disabled: act.busy }} onConfirm={() => void text.discard()} onClose={close} />
  if (asking === 'note') return <PublishNote busy={act.busy} onPublish={(summary, notify) => void text.publish(summary, notify).then(close)} onPlan={(at, summary, notify) => void plan(at, summary, notify)} onClose={close} />
  if (asking === 'status') return <StatusPick page={{ id, status }} space={frame.space?.key ?? ''} act={act} onClose={close} />
  return null
}

function Editor({ data, text, act, onAgain }: { data: EditData; text: Writing; act: Act; onAgain: () => void }) {
  const t = useT()
  const { fill } = useFormat()
  const visit = useVisit()
  const [asking, setAsking] = useState<Asked>(null)
  const { frame, id, draft, published, room } = data
  const isNarrow = useNarrow()
  const titled = text.title.trim() !== ''
  const empty = !published && text.title === '' && isBlank(text.doc)
  const close = async () => {
    if (empty) await text.discard()
    else if (await text.save()) void visit('get', `/pages/${id}`)
    else text.enter()
  }
  const choose = (entry: string) => {
    if (entry === 'discard' || entry === 'note') setAsking(entry)
    if (entry === 'save') void text.save()
  }
  return (
    <Frame title={fill('edit.heading', { title: text.title || t('untitled') })} frame={frame} at="page" act={act} typed={{ id, title: text.title }} titled unsaved={text.status === 'failed' || undefined} readable>
      <AppHeader title={text.title || t('untitled')} back={published ? t('page') : t('nav.pages')} onBack={() => void close()}>
        <Path frame={frame} />
        <Spacer />
        {isNarrow ? null : <IconButton icon="close" label={t('close')} onPress={() => void close()} />}
        <Button variant="filled" disabled={!titled || text.locked} onPress={() => void text.publish()}>
          {t('publish')}
        </Button>
        <Menu label={t('page.more')} icon="more" items={entries(t, data, titled)} onChoose={choose} />
      </AppHeader>
      {titled && asking === null ? <Hotkey keys="mod+enter" label={t('publish')} onPress={() => void text.publish()} /> : null}
      <Asking data={data} text={text} act={act} asking={asking} setAsking={setAsking} />
      {text.newer ? <Newer onTake={text.takeOther} onKeep={text.keepMine} /> : null}
      {text.conflict ? <Conflict busy={act.busy} onPublish={() => void text.overwrite()} onLook={() => void visit('get', `/pages/${id}/history?from=${draft.base || 1}&to=${draft.version}`)} /> : null}
      {draft.publish_at === null ? null : <Planned at={draft.publish_at} busy={act.busy} onCancel={() => void act.run('delete', `/pages/${id}/plan`)} />}
      {data.old === null ? null : <Old draft={data.old} busy={act.busy} onDelete={() => void act.run('delete', `/pages/${id}/draft/old`)} />}
      <Canvas
        below={<State data={data} text={text} onStatus={() => setAsking('status')} />}
        page={id}
        space={frame.space?.id}
        room={room}
        editor={text.editor}
        locked={text.locked}
        fills={data.blocks}
        offers={data.offers}
        title={text.title}
        emoji={frame.tree.find((node) => node.id === id)?.emoji ?? ''}
        doc={text.doc}
        images={data.images}
        onChange={text.change}
        onFile={text.add}
      />
      {empty && frame.space ? <Templates page={id} space={frame.space.key} onUse={() => onAgain()} /> : null}
    </Frame>
  )
}

type Shown = { data: EditData; onAgain: () => void }

function Alone({ data, onAgain }: Shown) {
  const act = useAct()
  return <Editor data={data} text={useOwn(data, act, onAgain)} act={act} onAgain={onAgain} />
}

function Together({ data, room, onAgain }: Shown & { room: number }) {
  const act = useAct()
  return <Editor data={data} text={useTogether(data, room, act)} act={act} onAgain={onAgain} />
}

export function EditPage(data: EditData) {
  const [round, setRound] = useState(0)
  const again = () => setRound(round + 1)
  return data.room === null ? <Alone key={`alone-${round}`} data={data} onAgain={again} /> : <Together key={data.room} data={data} room={data.room} onAgain={again} />
}
