import { Button, Callout, DropArea, Empty, FilePicker, Page, ProgressBar, ReadingRequest, Row, Stack, Text, Toast, useFormat, useNarrow, useRemember, useState, useT } from '@a-cloud/ui'
import { post, type Shelf as Props } from '../generated.ts'
import { Labels } from './Labels.tsx'
import { Camera } from './Camera.tsx'
import { Chosen } from './Chosen.tsx'
import { Details } from './Details.tsx'
import { Filters } from './Filters.tsx'
import { Hints, HintsDialog } from './Hints.tsx'
import { Inbox } from './Inbox.tsx'
import { Rows } from './Rows.tsx'
import { Side } from './Side.tsx'
import { Table } from './Table.tsx'
import { useKinds } from './said.ts'
import { useOffers } from './useOffers.ts'
import { useQueue, type Queue } from './useQueue.ts'
import { useFolders, useReach } from './useReach.ts'
import { useShelf, type Browsing } from './useShelf.ts'
import { FILES, useUploads } from './useUploads.ts'
import { isNarrowed, usedIn } from './wanted.ts'

function Going({ state, checking }: Pick<Props, 'state' | 'checking'>) {
  const t = useT()
  const { fill } = useFormat()
  const done = state.all - state.waiting
  const said = fill('progress', { done: String(done), all: String(state.all) })
  if (state.waiting > 0) {
    return (
      <Stack gap={1}>
        <Text tone="muted">{said}</Text>
        <ProgressBar value={done / state.all} label={said} />
      </Stack>
    )
  }
  return state.looking || checking ? <Text tone="muted">{t(state.looking ? 'looking' : 'checking')}</Text> : null
}

function Toasts({ browsing, queue }: { browsing: Browsing; queue: Queue }) {
  const t = useT()
  const { fill } = useFormat()
  const { act } = browsing
  const { undo } = queue
  if (act.message) return <Toast key={act.message} message={act.message} />
  return undo ? <Toast key={undo.at} message={fill(`done.${undo.what}`, { count: String(undo.ids.length) })} action={t('undo')} onAction={() => void queue.takeBack()} /> : null
}

function Outdated({ shelf, browsing }: { shelf: Props; browsing: Browsing }) {
  const t = useT()
  const { fill } = useFormat()
  const [left, setLeft] = useRemember('outdated', '')
  if (shelf.outdated === null || shelf.outdated.languages === left) return null
  const { count, languages } = shelf.outdated
  return (
    <Callout>
      <Row gap={2} wrap>
        <Text>{count === 1 ? t('outdated.one') : fill('outdated', { count: String(count) })}</Text>
        <Button onPress={() => void browsing.act.run('post', post('/languages'))}>{t('again')}</Button>
        <Button variant="text" onPress={() => setLeft(languages)}>{t('outdated.leave')}</Button>
      </Row>
    </Callout>
  )
}

function Library({ shelf, browsing, queue }: { shelf: Props; browsing: Browsing; queue: Queue }) {
  const t = useT()
  const { wanted, rows, state } = shelf
  const [look, setLook] = useRemember('look', 'rows')
  const row = rows.find(({ id }) => id === browsing.open)
  const isBlank = rows.length === 0
  const isAllChecked = wanted.show === 'open' && wanted.words === '' && usedIn(wanted) === 1
  return (
    <>
      <Stack gap={3}>
        <Outdated shelf={shelf} browsing={browsing} />
        <Going state={state} checking={shelf.checking} />
        <Chosen shelf={shelf} browsing={browsing} queue={queue} resting={<Filters shelf={shelf} browsing={browsing} look={look} onLook={setLook} />} />
        {isBlank && isNarrowed(wanted) ? <Empty icon={isAllChecked ? 'check' : 'search'} title={t(isAllChecked ? 'empty.open' : 'empty')} body={t(isAllChecked ? 'empty.open.text' : 'empty.text')}>{wanted.words.trim() === '' ? null : <Hints />}</Empty> : null}
        {isBlank && !isNarrowed(wanted) && !browsing.isBusy ? <Empty icon="folder" title={t('empty.folder')} body={t('empty.folder.text')} /> : null}
        {isBlank ? null : look === 'table' ? <Table shelf={shelf} browsing={browsing} /> : <Rows shelf={shelf} browsing={browsing} tiles={look === 'tiles'} />}
      </Stack>
      {row ? <Details row={row} shelf={shelf} browsing={browsing} queue={queue} /> : null}
    </>
  )
}

export function Shelf(given: Props) {
  const t = useT()
  const { named } = useKinds()
  const shelf = { ...given, kinds: named(given.kinds), folders: useFolders(given.folders) }
  const { wanted, rows, folders } = shelf
  const isNarrow = useNarrow()
  const browsing = useShelf(shelf)
  const queue = useQueue(shelf, browsing)
  const uploads = useUploads(shelf, browsing)
  const reaching = useReach(shelf, browsing)
  const offers = useOffers(browsing)
  const { act, seek } = browsing
  const [adding, setAdding] = useState(false)
  const [isHelping, setHelping] = useState(false)
  const add = async (folder: string) => {
    setAdding(false)
    const added = await act.ask<string>('post', post('/folders'), { folder })
    if (!added) return
    act.say(t(added === 'known' ? 'folder.known' : 'folder.added'))
    seek(wanted.words)
  }
  const isInbox = wanted.show === 'open' && rows.length > 0
  const row = isInbox && isNarrow ? rows.find(({ id }) => id === browsing.open) : undefined
  if (browsing.isPrinting && shelf.archive) return <Labels archive={shelf.archive} browsing={browsing} onClose={() => browsing.setPrinting(false)} />
  if (uploads.isShooting) return <Camera browsing={browsing} uploads={uploads} />
  const title = wanted.show ? t(`show.${wanted.show}`) : t('all')
  return (
    <Page title={title} fill={isInbox && (!isNarrow || row !== undefined)} search={{ placeholder: t('search'), value: wanted.words, hits: offers.hits, commands: [{ id: 'hints', label: t('hints'), icon: 'search' }] }} onSearch={seek} onSearchChange={offers.type} onCommand={(id) => (id === 'hints' ? setHelping(true) : offers.choose(id))}>
      <Side isChecking={row !== undefined} shelf={shelf} browsing={browsing} uploads={uploads} reaching={reaching} onAdd={() => setAdding(true)} />
      {shelf.full ? <Callout tone="warning">{t('full')}</Callout> : null}
      {shelf.cut ? <Callout>{t('cut')}</Callout> : null}
      <DropArea label={t('upload.drop')} accept={FILES} onDrop={uploads.take} />
      {folders.length === 0 ? (
        <Empty icon="folder" title={t('start')} body={t('start.text')}>
          <Row gap={2} wrap>
            {reaching.isOffered ? <Button variant="filled" onPress={reaching.begin}>{t('reach')}</Button> : null}
            <Button variant={reaching.isOffered ? undefined : 'filled'} onPress={() => setAdding(true)}>{t('folder.add')}</Button>
          </Row>
        </Empty>
      ) : isInbox ? (
        <Inbox shelf={shelf} browsing={browsing} queue={queue} />
      ) : (
        <Library shelf={shelf} browsing={browsing} queue={queue} />
      )}
      <FilePicker label={t('folder.add')} kind="folder" open={adding} onClose={() => setAdding(false)} onChoose={({ id }) => void add(String(id))} />
      <FilePicker label={t('desk')} kind="folder" write="needed" open={uploads.isAsking} onClose={uploads.leave} onChoose={({ id, write }) => void uploads.choose(String(id), write !== false)} />
      <ReadingRequest open={reaching.isAsking} onAnswer={reaching.answer} onClose={reaching.leave} />
      <HintsDialog open={isHelping} onClose={() => setHelping(false)} />
      <Toasts browsing={browsing} queue={queue} />
    </Page>
  )
}
