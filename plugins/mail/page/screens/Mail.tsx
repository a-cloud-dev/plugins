import { Button, Empty, Hotkey, Row, Stack, Text, useEffect, useRef, useState, useT, useVisit } from '@a-cloud/ui'
import { ComposePanel } from '../parts/ComposePanel.tsx'
import { ConversationView } from '../parts/ConversationView.tsx'
import { DeedBar, type Asked } from '../parts/DeedBar.tsx'
import { FilterDialog } from '../parts/FilterDialog.tsx'
import { KeysDialog } from '../parts/KeysDialog.tsx'
import { ListBar } from '../parts/ListBar.tsx'
import { MessageList } from '../parts/MessageList.tsx'
import { SearchBar } from '../parts/SearchBar.tsx'
import type { Answer } from '../parts/MessageCard.tsx'
import { useTeller } from '../shared/act.ts'
import { Frame } from '../shared/Frame.tsx'
import { mailPath, placePath } from '../shared/paths.ts'
import { placeName } from '../shared/places.ts'
import { NOTHING } from '../shared/query.ts'
import type { Act, Conditions, Mail as View, Message } from '../shared/types.ts'
import { forPage, keyName, listener, type Keys } from '../state/keys.ts'
import { useCompose } from '../state/useCompose.ts'
import { useLearning } from '../state/useLearning.ts'
import { useMailbox } from '../state/useMailbox.ts'

const BELOW = 280

export function Mail(view: View) {
  const t = useT()
  const visit = useVisit()
  const { frame, open } = view
  const teller = useTeller()
  const box = useMailbox(view, teller)
  const compose = useCompose(frame, teller, box.refresh)
  const [asked, ask] = useState<Asked>('')
  const [filter, setFilter] = useState<Conditions | null>(null)
  const [help, setHelp] = useState(false)
  const [focus, setFocus] = useState(0)
  const [hear] = useState(listener)
  const started = useRef('')
  useLearning(frame.person)

  useEffect(() => {
    if (view.compose === '' || started.current === view.compose) return
    started.current = view.compose
    if (/^\d+$/.test(view.compose)) void compose.resume(view.compose)
    else compose.begin(view.compose.includes('@') ? view.compose : '')
  }, [view.compose])
  useEffect(() => {
    if (view.gone) teller.say(t('conversation.gone'))
  }, [view.gone])

  const { place } = box.where
  const isSplit = frame.prefs.pane !== 'none'
  const isBelow = frame.prefs.pane === 'below' && open !== null
  const listed = !open || isSplit
  const aimed = open ? [open.id] : box.chosen.length > 0 ? box.chosen : box.current ? [box.current] : []
  const touched = box.rows.filter((row) => aimed.includes(row.id))
  const run = (act: Act, value = '', name = '') => void box.act({ act, talks: aimed, value, name })

  const openRow = (id: string) => {
    if (place === 'drafts') return void compose.resume(box.rows.find((row) => row.id === id)?.message ?? id)
    if (place === 'scheduled') return void unplan(id)
    box.open(id)
  }
  const unplan = async (id: string) => {
    const submission = box.rows.find((row) => row.id === id)?.submission
    const found = await teller.ask<{ draft: string }>('post', '/cancel', { submission })
    if (found === null) return
    teller.say(t('sent.stopped'))
    await compose.resume(found.draft)
    await box.refresh()
  }
  const answer = (kind: Answer, message?: Message) => {
    const to = message ?? open?.messages.findLast((one) => !one.draft && one.body !== null)
    if (!open || !to) return
    if (kind === 'edit') void compose.resume(to.id)
    else compose.answer(open, to, kind)
  }
  const step = (by: 1 | -1) => {
    if (open && !isSplit) return box.beside(by) === '' ? undefined : box.open(box.beside(by))
    const next = box.rows[box.rows.findIndex((row) => row.id === box.current) + by]
    if (!next) return
    box.setCurrent(next.id)
    if (open) box.open(next.id)
  }
  const flip = (on: Act, off: Act, is: boolean) => () => run(is ? off : on)
  const starred = open ? open.messages.some((message) => message.starred) : touched.every((row) => row.starred)
  const unread = touched.some((row) => row.unread)
  const muted = open ? open.muted : touched.some((row) => row.muted)
  const pick = (of: (row: (typeof box.rows)[number]) => boolean) => () => box.choose(box.rows.filter(of).map((row) => row.id))
  const newest = open?.messages.findLast((one) => !one.draft)
  const several = (newest?.to.length ?? 0) + (newest?.cc.length ?? 0) > 1
  const go = (name: string) => () => void visit('get', placePath(name))

  const keys: Keys = {
    j: () => step(1),
    k: () => step(-1),
    n: () => step(1),
    p: () => step(-1),
    o: () => (box.current ? openRow(box.current) : undefined),
    enter: () => (listed && box.current ? openRow(box.current) : undefined),
    u: () => (open ? box.close() : undefined),
    x: () => (box.current ? box.toggle(box.current, false) : undefined),
    e: () => run('archive'),
    '#': () => run('trash'),
    '!': () => run('spam'),
    m: flip('mute', 'unmute', muted),
    s: flip('star', 'unstar', starred),
    I: () => run('read'),
    U: () => run('unread'),
    b: () => ask('snooze'),
    l: () => ask('label'),
    v: () => ask('move'),
    c: () => compose.begin(),
    r: () => answer(frame.prefs.reply_all && several ? 'all' : 'reply'),
    a: () => answer('all'),
    f: () => answer('forward'),
    z: () => void teller.undo?.run(),
    '/': () => setFocus(focus + 1),
    '?': () => setHelp(true),
    '* a': pick(() => true),
    '* n': () => box.choose([]),
    '* r': pick((row) => !row.unread),
    '* u': pick((row) => row.unread),
    '* s': pick((row) => row.starred),
    '* t': pick((row) => !row.starred),
    'g i': go('inbox'),
    'g s': go('starred'),
    'g b': go('snoozed'),
    'g t': go('sent'),
    'g d': go('drafts'),
    'g a': go('all'),
  }

  const here = mailPath(box.where, { open: open?.id ?? '' })
  const bar = <DeedBar frame={frame} place={open?.away ?? (view.query === '' ? place : 'all')} labels={open ? open.labels : (touched[0]?.labels ?? [])} unread={unread} muted={muted} asked={asked} ask={ask} run={run} teller={teller} here={here} />
  const title = view.query === '' ? placeName(t, frame, place) : t('search.results')
  const list = (
    <Stack gap={2}>
      <ListBar view={view} box={box} teller={teller} bar={open ? null : bar} forced={asked !== ''} onFilter={() => setFilter({ ...NOTHING, words: view.query })} />
      {box.rows.length === 0 ? <Nothing view={view} /> : <MessageList height={isBelow ? BELOW : undefined} frame={frame} box={box} open={open?.id ?? ''} onOpen={openRow} onAct={(act, id) => (act === 'snooze' ? (box.choose([id]), box.setCurrent(id), ask('snooze')) : void box.act({ act, talks: [id] }))} onKey={(key) => hear(keys, key)} />}
    </Stack>
  )
  const conversation = open ? <ConversationView frame={frame} open={open} box={box} teller={teller} bar={bar} onAnswer={answer} onFilter={(from) => setFilter({ ...NOTHING, from })} /> : null

  return (
    <Frame title={title} frame={frame} place={view.query === '' ? place : ''} here={here} teller={teller} onCompose={() => compose.begin()} tools={<SearchBar where={box.where} focus={focus} onFilter={setFilter} />} panel={compose.writing ? <ComposePanel frame={frame} compose={compose} teller={teller} /> : null}>
      {isSplit && open ? <Stack columns={isBelow ? undefined : 2} gap={4}>{list}{conversation}</Stack> : (conversation ?? list)}
      {filter ? <FilterDialog frame={frame} start={filter} teller={teller} onClose={() => setFilter(null)} onDone={() => (setFilter(null), void box.refresh())} /> : null}
      {help ? <KeysDialog onClose={() => setHelp(false)} /> : null}
      {forPage(keys).map((key) => (
        <Hotkey key={key} keys={key} label={t(keyName(key))} onPress={() => keys[key]?.()} />
      ))}
    </Frame>
  )
}

function Nothing({ view }: { view: View }) {
  const t = useT()
  const visit = useVisit()
  const { query, place, unread } = view
  const [kind = ''] = place.split(':')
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
  return (
    <Empty title={t(`empty.${kind}`)} body={t(`empty.${kind}.body`)} icon={kind === 'inbox' ? 'inbox' : 'list'}>
      <Text>{''}</Text>
    </Empty>
  )
}
