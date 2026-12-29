import { AppHeader, Button, Empty, Hotkey, Row, Stack, Text, useEffect, useNarrow, useRef, useState, useT } from '@a-cloud/ui'
import { ComposeBelow } from '../parts/ComposeBelow.tsx'
import { ConversationView } from '../parts/ConversationView.tsx'
import { DeedAsks, DeedBar, type Asked } from '../parts/DeedBar.tsx'
import { FilterDialog } from '../parts/FilterDialog.tsx'
import { LeaveAsk } from '../parts/LeaveAsk.tsx'
import { ListBar } from '../parts/ListBar.tsx'
import { NoAddress } from '../parts/NoAddress.tsx'
import { MessageList } from '../parts/MessageList.tsx'
import { SearchOptions } from '../parts/SearchOptions.tsx'
import type { Answer } from '../parts/MessageCard.tsx'
import { useTeller, type Teller } from '../shared/act.ts'
import { addressTitle, fill, headline } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { boxOf, mailPath, setupPath, stayIn } from '../shared/paths.ts'
import { placeName } from '../shared/places.ts'
import { NOTHING } from '../shared/query.ts'
import type { Act, Conditions, Mail as View, Message } from '../shared/types.ts'
import { listener, named } from '../state/keys.ts'
import { useKeys } from '../state/useKeys.ts'
import { useCompose, type Compose } from '../state/useCompose.ts'
import { useInline } from '../state/useInline.ts'
import { useLearning } from '../state/useLearning.ts'
import { hasAddress, ownAddress, useOpener, type Opener } from '../state/useOpener.ts'
import { useReturn } from '../state/useReturn.ts'
import { useSearch } from '../state/useSearch.ts'
import { useWindows } from '../state/windows.ts'
import { useRowMenu } from '../state/useRowMenu.ts'
import { useMailbox, type Mailbox } from '../state/useMailbox.ts'
import { useGoing } from '../shared/visit.ts'

const BELOW = 280

function useArrival(view: View, isBack: boolean, opener: Opener, teller: Teller) {
  const t = useT()
  const started = useRef(isBack ? view.compose : '')
  useEffect(() => {
    if (view.compose === '' || started.current === view.compose) return
    started.current = view.compose
    if (/^\d+$/.test(view.compose)) void opener.resume(view.frame, view.compose)
    else opener.begin(view.frame, view.compose.includes('@') ? view.compose : '')
  }, [view.compose])
  useEffect(() => {
    if (view.gone) teller.say(t('conversation.gone'))
  }, [view.gone])
}

function useOpening(view: View, box: Mailbox, compose: Compose, opener: Opener, teller: Teller) {
  const t = useT()
  const { open, frame } = view
  const { place } = box.where
  const [seen, setSeen] = useState<string[]>([])
  const openRow = (id: string) => {
    if (place === 'drafts' && boxOf(frame.person) === '') return void opener.resume(frame, box.rows.find((row) => row.id === id)?.message ?? id)
    if (place === 'scheduled') return void unplan(id)
    box.open(id)
  }
  const unplan = async (id: string) => {
    const submission = box.rows.find((row) => row.id === id)?.submission
    if (submission === undefined || !(await opener.callBack(frame, submission))) return
    teller.say(t('sent.stopped'))
    await box.refresh()
  }
  const newest = open?.messages.findLast((one) => !one.draft && !one.leaving && one.body !== null)
  const answer = (kind: Answer, message?: Message) => {
    const to = message ?? newest
    if (!open) return
    if (boxOf(frame.person) !== '') return teller.say(t('box.silent'))
    if (!hasAddress(frame)) return teller.say(t('address.none'))
    if (!to || to.leaving) return teller.say(t('leaving.answer'))
    if (kind === 'edit') void opener.resume(frame, to.id)
    else compose.answer(open, to, kind, seen.includes(to.id))
  }
  return { openRow, answer, isSeen: newest !== undefined && seen.includes(newest.id), onSeen: (message: string) => setSeen((all) => (all.includes(message) ? all : [...all, message])) }
}

export function Mail(view: View) {
  const isConnected = stayIn(view.frame.person) !== ''
  const t = useT()
  const { frame, open } = view
  const teller = useTeller()
  const windows = useWindows()
  const box = useMailbox(view, teller, windows)
  const opener = useOpener(teller, windows)
  const compose = useCompose({ frame, teller, refresh: box.refresh, onSent: (answer) => windows.sent({ answer, frame }), onDiscard: (start) => windows.threw({ start, frame }) })
  const [asked, ask] = useState<Asked>('')
  const [filter, setFilter] = useState<Conditions | null>(null)
  const [hear] = useState(listener)
  const narrow = useNarrow()
  const isReading = useLearning(frame.person, view.query !== '', () => void box.refresh())

  useArrival(view, useReturn(frame, windows, compose.writing ?? { draft: '', line: '' }, opener), opener, teller)

  const { place } = box.where
  const isSplit = frame.prefs.pane !== 'none' && !narrow
  const isBelow = isSplit && frame.prefs.pane === 'below' && open !== null
  const listed = !open || isSplit
  const { openRow, answer, isSeen, onSeen } = useOpening(view, box, compose, opener, teller)
  const menu = useRowMenu({ box, open, asked, ask, answer, isSeen })
  const isMeant = menu.meant.length > 0
  const aimed = isMeant ? menu.meant : open ? [open.id] : box.chosen.length > 0 ? box.chosen : box.current ? [box.current] : []
  const touched = box.rows.filter((row) => aimed.includes(row.id))
  const run = (act: Act, value = '', name = '') => void box.act({ act, talks: aimed, value, name })

  const starred = open ? open.messages.some((message) => message.starred) : touched.every((row) => row.starred)
  const unread = touched.some((row) => row.unread)
  const muted = open ? open.muted : touched.some((row) => row.muted)
  const onCompose = !isConnected && hasAddress(frame) ? () => opener.begin(frame) : undefined
  const keys = useKeys({ view, box, onCompose: onCompose ?? (() => teller.say(t('box.silent'))), teller, listed, starred, muted, run, ask, answer: menu.reply, openRow })

  const search = useSearch(box.where, view.searched, onCompose)
  const here = mailPath(box.where, { open: open?.id ?? '' })
  const deeds = { frame, place: open?.away ?? (view.query === '' ? place : 'all'), asked, ask, run }
  const bar = <DeedBar {...deeds} unread={unread} muted={muted} stars={open ? [starred] : touched.map((row) => row.starred)} narrow={narrow && open !== null} />
  useEffect(() => windows.setHere(here), [here])
  const isAlone = open !== null && !isSplit
  const title = isAlone ? headline(open.subject) || t('subject.none') : view.query === '' ? placeName(t, frame, place) : t('search.results')
  const list = (
    <Stack gap={2}>
      <ListBar view={view} box={box} teller={teller} bar={open ? null : bar} narrow={narrow} onDates={search.openDates} onFilter={() => setFilter({ ...NOTHING, words: view.query })} />
      {isReading && view.query !== '' ? <Text tone="muted">{t('search.reading')}</Text> : null}
      {box.rows.length === 0 ? <Nothing view={view} onSearch={box.more ? () => void box.loadMore() : undefined} /> : <MessageList height={isBelow ? BELOW : undefined} frame={frame} box={box} marked={view.marked} open={open?.id ?? ''} onOpen={openRow} menu={menu.entries} onMenu={menu.choose} onAct={(act, id) => menu.act(id, act)} onKey={(key) => hear(keys, key)} />}
    </Stack>
  )
  const { writing } = compose
  const isBare = !isConnected && !hasAddress(frame) && open === null && box.rows.length === 0
  const isBeside = !narrow && open !== null && writing !== null && writing.below.talk === open.id && open.messages.some((message) => !message.draft)
  const toWindow = useInline({ frame, compose, windows, isBeside, open: open?.id ?? '', refresh: box.refresh })
  const written = isBeside ? { after: writing.below.message, drafts: [writing.draft, writing.below.draft], node: <ComposeBelow frame={frame} compose={compose} teller={teller} onLeave={toWindow} /> } : null
  const conversation = open ? <ConversationView marked={view.marked} narrow={narrow} written={written} onKey={(key) => hear(keys, key)} onSeen={onSeen} frame={frame} open={open} box={box} teller={teller} bar={bar} onAnswer={answer} onFilter={(from) => setFilter({ ...NOTHING, from })} onWrite={(address) => opener.begin(frame, address)} /> : null

  return (
    <Frame title={title} isOwn={isAlone} frame={frame} place={view.query === '' ? place : ''} here={here} teller={teller} onCompose={narrow && isAlone ? undefined : onCompose} search={isBare ? undefined : search.told}>
      {isConnected || hasAddress(frame) ? null : <NoAddress hasMail={!isBare} />}
      {narrow && open ? <AppHeader title={headline(open.subject) || t('subject.none')} back={view.query === '' ? placeName(t, frame, place) : t('search.results')} onBack={box.close} /> : null}
      {isBare ? null : isSplit && open ? <Stack columns={isBelow ? undefined : 2} gap={4}>{list}{conversation}</Stack> : (conversation ?? list)}
      {search.opened ? <SearchOptions {...search.opened} onClose={search.close} onFind={search.find} onFilter={(conditions) => (search.close(), setFilter(conditions))} /> : null}
      <DeedAsks {...deeds} labels={open && !isMeant ? [open.labels] : touched.map((row) => row.labels)} teller={teller} here={here} />
      {menu.left?.leave ? <LeaveAsk name={menu.left.face} {...menu.left.leave} teller={teller} onClose={menu.stay} onLeft={() => void box.refresh()} /> : null}
      {filter ? <FilterDialog frame={frame} start={filter} teller={teller} onClose={() => setFilter(null)} onDone={() => (setFilter(null), void box.refresh())} /> : null}
      {(windows.isWriting ? [] : named(keys)).map(({ key, name, group }) => (
        <Hotkey key={key} keys={key} label={t(name)} group={t(group)} onPress={() => keys[key]?.()} />
      ))}
    </Frame>
  )
}

function Nothing({ view, onSearch }: { view: View; onSearch: (() => void) | undefined }) {
  const t = useT()
  const visit = useGoing()
  const { query, place, unread } = view
  const [kind = ''] = place.split(':')
  if (onSearch) {
    return (
      <Empty title={t('empty.search.on')} body={t('empty.search.on.body')} icon="search">
        <Button onPress={onSearch}>{t('empty.search.on.do')}</Button>
      </Empty>
    )
  }
  if (query !== '') {
    return (
      <Empty title={t('empty.search')} body={t('empty.search.body')} icon="search">
        <Row gap={2}>
          <Button onPress={() => void visit('get', mailPath({ place: 'inbox', query: `${query} in:anywhere`, unread: false }))}>{t('empty.search.all')}</Button>
        </Row>
      </Empty>
    )
  }
  if (unread) return <Empty title={t('empty.unread')} icon="check" />
  if (kind === 'inbox' && boxOf(view.frame.person) === '' && view.frame.folders.every((one) => one.total === 0)) {
    return (
      <Empty title={t('empty.fresh')} body={fill(t('empty.fresh.body'), { address: addressTitle(ownAddress(view.frame)) })} icon="inbox">
        <Button onPress={() => void visit('get', setupPath('accounts'))}>{t('empty.fresh.do')}</Button>
      </Empty>
    )
  }
  return (
    <Empty title={t(`empty.${kind}`)} body={t(`empty.${kind}.body`)} icon={kind === 'inbox' ? 'inbox' : 'list'}>
      <Text>{''}</Text>
    </Empty>
  )
}
