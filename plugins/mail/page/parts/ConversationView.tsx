import { Button, Callout, IconButton, Row, Spacer, Stack, Tag, Text, TitleField, useCall, useEffect, useState, useT } from '@a-cloud/ui'
import { get, post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { boxed, mailPath } from '../shared/paths.ts'
import { UndoLine } from '../shared/Frame.tsx'
import { colourOf } from '../shared/colours.ts'
import { addressTitle, fill, headline, many, soon } from '../shared/format.ts'
import type { Sought } from '../../surface/list/types.ts'
import type { Act, Conversation, Frame, Message } from '../shared/types.ts'
import { paperOf, picturesOf } from '../state/paper.ts'
import { shownIds, type Mailbox } from '../state/useMailbox.ts'
import { ClosedLetters } from './ClosedLetters.tsx'
import type { Printing } from './Content.tsx'
import { Keeping } from './Keeping.tsx'
import type { LettersEvents } from './Letters.tsx'
import { Inset, MessageCard, type Answer, type CardAct } from './MessageCard.tsx'
import { useGoing } from '../shared/visit.ts'

type Children = Parameters<typeof Row>[0]['children']
type Props = Omit<LettersEvents, 'on'> & {
  frame: Frame
  open: Conversation
  marked: Sought
  box: Mailbox
  teller: Teller
  bar: Children
  narrow: boolean
  written: { after: string; drafts: string[]; node: Children } | null
  onAnswer: (answer: Answer, message: Message) => void
  onFilter: (from: string) => void
  onWrite: (address: string) => void
  onSeen: (message: string) => void
}

function runsOf(messages: Message[], isOpen: (message: Message) => boolean): Message[][] {
  const runs: Message[][] = []
  for (const message of messages) {
    const before = runs.at(-1)
    if (before?.[0] && !isOpen(before[0]) && !isOpen(message)) before.push(message)
    else runs.push([message])
  }
  return runs
}

function useOpened(open: Conversation, box: Mailbox) {
  const [shut, setShut] = useState<string[]>([])
  const call = useCall()
  useEffect(() => setShut([]), [open.id])
  const unread = open.messages.some((message) => !message.read && !message.draft)
  const newest = open.messages.at(-1)?.id
  useEffect(() => {
    if (!unread) return
    void call('post', boxed(post('/do')), { act: 'read', talks: [open.id] }).then(() => box.show(shownIds(open), open.with_files ? '1' : ''))
  }, [open.id, newest])
  const files = open.messages.some((message) => (message.body?.files.length ?? 0) > 0)
  useEffect(() => {
    if (files && !open.with_files) void box.show(shownIds(open), '1')
  }, [open.id, files, open.with_files])
  return { shut, setShut }
}

function useActs({ open, box, teller, onFilter }: Pick<Props, 'open' | 'box' | 'teller' | 'onFilter'>) {
  const t = useT()
  const visit = useGoing()
  const one = async (message: Message, act: Act) => {
    await box.act({ act, talks: [open.id], messages: [message.id, message.twin].filter(Boolean) })
  }
  return (message: Message, act: CardAct) => {
    const { address } = message.from
    if (act === 'star') return void one(message, message.starred ? 'unstar' : 'star')
    if (act === 'unread' || act === 'trash' || act === 'delete') return void one(message, act)
    if (act === 'original') return void visit('get', boxed(get(`/original/${message.id}`)))
    if (act === 'filter') return onFilter(address)
    if (act === 'search') return void visit('get', mailPath({ place: 'inbox', query: `from:${address}`, unread: false }))
    if (act === 'left') return void box.refresh()
    const on = act === 'block'
    void teller.ask('post', post('/block'), { address, on }).then((done) => {
      if (done === null) return
      teller.say(fill(t(on ? 'sender.blocked' : 'sender.unblocked'), { address: addressTitle(address) }))
      void box.refresh()
    })
  }
}

function usePrinting({ open, box }: Pick<Props, 'open' | 'box'>) {
  const t = useT()
  const [asked, setAsked] = useState<{ message: string; isAll: boolean; isLoaded: boolean } | null>(null)
  const [printing, setPrinting] = useState<(Printing & { message: string }) | null>(null)
  const chosen = asked ? open.messages.filter((one) => !one.draft && (asked.isAll || one.id === asked.message)) : []
  const isWhole = chosen.every((one) => one.body !== null && picturesOf(one).every((file) => file.ready))
  const isReady = asked !== null && (isWhole || asked.isLoaded)
  useEffect(() => {
    if (!asked || !isReady) return
    setPrinting({ message: asked.message, paper: paperOf(t, open.subject, chosen), files: chosen.flatMap(picturesOf) })
    setAsked(null)
  }, [asked, isReady])
  const print = (message: string, isAll: boolean) => {
    setAsked({ message, isAll, isLoaded: false })
    const ids = open.messages.filter((one) => !one.draft && (isAll || one.id === message)).map((one) => one.id)
    void box.show([...new Set([...shownIds(open), ...ids])], '1').then(() => setAsked((now) => now && { ...now, isLoaded: true }))
  }
  return { printing, print, printed: () => setPrinting(null) }
}

function Notices({ open, box }: Pick<Props, 'open' | 'box'>) {
  const t = useT()
  const act = (name: Act) => () => void box.act({ act: name, talks: [open.id] })
  return (
    <>
      {open.until ? <Callout tone="info" title={fill(t('snoozed.until'), { when: soon(t, open.until) })}><Row gap={2}><Button onPress={act('unsnooze')}>{t('act.unsnooze')}</Button></Row></Callout> : null}
      {open.away === 'spam' ? <Callout tone="warning" title={t('spam.why')}><Row gap={2}><Button onPress={act('inbox')}>{t('spam.not')}</Button></Row></Callout> : null}
    </>
  )
}

function Above({ box, open, teller, bar, narrow }: Pick<Props, 'box' | 'open' | 'teller' | 'bar' | 'narrow'>) {
  const t = useT()
  const at = box.rows.findIndex((row) => row.id === open.id) + 1
  const [previous, next] = [box.beside(-1), box.beside(1)]
  return (
    <Row gap={1} stays>
      {narrow ? null : <IconButton icon="arrow-left" label={t('back')} onPress={box.close} />}
      {bar}
      <Spacer />
      <UndoLine teller={teller} />
      {at > 0 && !narrow ? <Text tone="muted" size="small">{fill(t('at.of'), { at, all: `${box.rows.length}${box.more ? '+' : ''}` })}</Text> : null}
      <IconButton icon="arrow-up" label={t('previous')} disabled={previous === ''} onPress={() => box.open(previous)} />
      <IconButton icon="arrow-down" label={t('next')} disabled={next === ''} onPress={() => box.open(next)} />
    </Row>
  )
}

function Subject({ frame, open }: Pick<Props, 'frame' | 'open'>) {
  const t = useT()
  const labels = open.labels.flatMap((keyword) => frame.labels.find((label) => label.keyword === keyword) ?? [])
  return (
    <>
      <TitleField label={t('subject')} value={headline(open.subject) || t('subject.none')} readOnly />
      {labels.length > 0 ? <Row gap={1} wrap>{labels.map(({ keyword, name, colour }) => <Tag key={keyword} label={name} signal={colourOf(colour)} />)}</Row> : null}
    </>
  )
}

export function ConversationView(props: Props) {
  const { frame, open, box, teller, bar, marked, narrow, written, onAnswer, onFilter, onWrite, onSeen, onKey } = props
  const t = useT()
  const { shut, setShut } = useOpened(open, box)
  const messages = open.messages.filter((message) => !written?.drafts.includes(message.id))
  const last = messages.findLast((message) => !message.draft)?.id ?? ''
  const isOpen = (message: Message) => !message.draft && !shut.includes(message.id) && (message.body !== null || message.id === last)
  const runs = runsOf(messages, isOpen)
  const acted = useActs({ open, box, teller, onFilter })
  const { printing, print, printed } = usePrinting({ open, box })
  const act = (message: string, chosen: CardAct): boolean => {
    if (chosen === 'keep') setKeeping(message)
    else if (chosen === 'print' || chosen === 'print_all') print(message, chosen === 'print_all')
    else return false
    return true
  }
  const [keeping, setKeeping] = useState('')
  const own = frame.identities.map((one) => one.address.toLowerCase())
  const show = (id: string) => {
    const message = messages.find((one) => one.id === id)
    if (message?.draft) return onAnswer('edit', message)
    setShut(shut.filter((one) => one !== id))
    if (!message?.body) void box.show([...shownIds(open), id], '')
  }
  const heard = { onKey, on: { open: show } }
  const after = written && messages.some((message) => message.id === written.after && isOpen(message)) ? written.after : last
  return (
    <Stack gap={2}>
      <Above box={box} open={open} teller={teller} bar={bar} narrow={narrow} />
      <Subject key={open.id} frame={frame} open={open} />
      <Notices open={open} box={box} />
      {runs.map((run, at) => {
        const [first] = run
        const before = runs[at - 1]?.[0]
        if (!first) return null
        if (!isOpen(first)) return <ClosedLetters key={first.id} run={run} below={at < runs.length - 1} marked={marked.text} {...heard} />
        const answering = written !== null && after === first.id
        return (
          <Stack key={first.id} gap={4}>
            <MessageCard several={messages.filter((message) => !message.draft).length > 1} printing={printing?.message === first.id ? printing : null} onPrinted={printed} allFirst={frame.prefs.reply_all} own={own} message={first} last={first.id === last} ruled={before !== undefined && isOpen(before)} narrow={narrow} answering={answering} onNeed={(file) => void box.show(shownIds(open), file)} marked={marked.text} wanted={box.wanted} onFound={box.found} teller={teller} onKey={onKey} onWrite={onWrite} onAnswer={(answer) => onAnswer(answer, first)} onAct={(chosen) => void (act(first.id, chosen) || acted(first, chosen))} onFold={() => setShut([...shut, first.id])} onSeen={() => onSeen(first.id)} />
            {answering ? <Inset narrow={narrow}>{written.node}</Inset> : null}
          </Stack>
        )
      })}
      {keeping === '' ? null : <Keeping key={keeping} message={keeping} files={[]} teller={teller} onClose={() => setKeeping('')} />}
      {open.hidden > 0 ? <Text tone="muted" size="small">{many(t, 'hidden', open.hidden)}</Text> : null}
    </Stack>
  )
}
