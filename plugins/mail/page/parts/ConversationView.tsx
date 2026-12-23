import { Button, Callout, List, Row, Spacer, Stack, Tag, Text, useCall, useEffect, useState, useT, useVisit, type Signal } from '@a-cloud/ui'
import { get, post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { UndoLine } from '../shared/Frame.tsx'
import { many, soon, fill } from '../shared/format.ts'
import type { Act, Conversation, Frame, Message } from '../shared/types.ts'
import { shownIds, type Mailbox } from '../state/useMailbox.ts'
import { Closed, MessageCard, type Answer, type CardAct } from './MessageCard.tsx'

type Props = { frame: Frame; open: Conversation; box: Mailbox; teller: Teller; bar: Parameters<typeof Row>[0]['children']; onAnswer: (answer: Answer, message: Message) => void; onFilter: (from: string) => void }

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
    void call('post', post('/do'), { act: 'read', talks: [open.id] }).then(() => box.refresh())
  }, [open.id, newest])
  const files = open.messages.some((message) => (message.body?.files.length ?? 0) > 0)
  useEffect(() => {
    if (files && !open.with_files) void box.show(shownIds(open), true)
  }, [open.id, files, open.with_files])
  return { shut, setShut }
}

function useActs({ open, box, teller, onFilter }: Pick<Props, 'open' | 'box' | 'teller' | 'onFilter'>) {
  const t = useT()
  const visit = useVisit()
  const one = async (message: Message, act: Act) => {
    await box.act({ act, talks: [open.id], messages: [message.id] })
  }
  return (message: Message, act: CardAct) => {
    const { address } = message.from
    if (act === 'star') return void one(message, message.starred ? 'unstar' : 'star')
    if (act === 'unread' || act === 'trash' || act === 'delete') return void one(message, act)
    if (act === 'original') return void visit('get', get(`/original/${message.id}`))
    if (act === 'filter') return onFilter(address)
    if (act === 'search') return void visit('get', `/?q=${encodeURIComponent(`from:${address}`)}`)
    const on = act === 'block'
    void teller.ask('post', post('/block'), { address, on }).then((done) => {
      if (done === null) return
      teller.say(fill(t(on ? 'sender.blocked' : 'sender.unblocked'), { address }))
      void box.refresh()
    })
  }
}

export function ConversationView({ frame, open, box, teller, bar, onAnswer, onFilter }: Props) {
  const t = useT()
  const { shut, setShut } = useOpened(open, box)
  const last = open.messages.findLast((message) => !message.draft)?.id ?? ''
  const isOpen = (message: Message) => !message.draft && !shut.includes(message.id) && (message.body !== null || message.id === last)
  const runs = runsOf(open.messages, isOpen)
  const show = (id: string) => {
    setShut(shut.filter((one) => one !== id))
    const has = open.messages.find((message) => message.id === id)?.body
    if (!has) void box.show([...shownIds(open), id], false)
  }
  const acted = useActs({ open, box, teller, onFilter })
  const labels = open.labels.flatMap((keyword) => frame.labels.find((label) => label.keyword === keyword) ?? [])
  const [previous, next] = [box.beside(-1), box.beside(1)]
  const at = box.rows.findIndex((row) => row.id === open.id) + 1
  const own = frame.identities.map((one) => one.address.toLowerCase())
  return (
    <Stack gap={4}>
      <Row gap={1} wrap>
        <Button variant="text" onPress={box.close}>{`← ${t('back')}`}</Button>
        {bar}
        <Spacer />
        <UndoLine teller={teller} />
        {at > 0 ? <Text tone="muted" size="small">{fill(t('at.of'), { at, all: `${box.rows.length}${box.more ? '+' : ''}` })}</Text> : null}
        <Button variant="text" disabled={previous === ''} onPress={() => box.open(previous)}>{`‹ ${t('previous')}`}</Button>
        <Button variant="text" disabled={next === ''} onPress={() => box.open(next)}>{`${t('next')} ›`}</Button>
      </Row>
      <Row gap={2} wrap>
        <Text size="large">{open.subject || t('subject.none')}</Text>
        {labels.map((label) => (
          <Tag key={label.keyword} label={label.name} signal={label.colour as Signal} />
        ))}
      </Row>
      {open.until ? <Callout tone="info" title={fill(t('snoozed.until'), { when: soon(t, open.until) })}><Row gap={2}><Button onPress={() => void box.act({ act: 'unsnooze', talks: [open.id] })}>{t('act.unsnooze')}</Button></Row></Callout> : null}
      {open.away === 'spam' ? <Callout tone="warning" title={t('spam.why')}><Row gap={2}><Button onPress={() => void box.act({ act: 'inbox', talks: [open.id] })}>{t('spam.not')}</Button></Row></Callout> : null}
      {runs.map((run) => {
        const [first] = run
        if (!first) return null
        if (!isOpen(first)) return <List key={first.id} label={t('talk.messages')}>{run.map((message) => <Closed key={message.id} message={message} onOpen={() => (message.draft ? onAnswer('edit', message) : show(message.id))} />)}</List>
        return <MessageCard key={first.id} allFirst={frame.prefs.reply_all} own={own} message={first} last={first.id === last} withFiles={open.with_files} teller={teller} onAnswer={(answer) => onAnswer(answer, first)} onAct={(act) => acted(first, act)} onFold={() => setShut([...shut, first.id])} />
      })}
      {open.hidden > 0 ? <Text tone="muted" size="small">{many(t, 'hidden', open.hidden)}</Text> : null}
    </Stack>
  )
}
