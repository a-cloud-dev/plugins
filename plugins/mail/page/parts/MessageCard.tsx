import { Menu, Row, Stack, Text, Button, WhenVisible, useState, useT } from '@a-cloud/ui'
import type { ClosedLetter } from '../../surface/list/types.ts'
import type { Teller } from '../shared/act.ts'
import { addressTitle, count, fill, full, headline, leaveSaid, short, type Texts } from '../shared/format.ts'
import { nameOf, written } from '../shared/people.ts'
import { Attachments } from './Attachments.tsx'
import { Content, type Printing } from './Content.tsx'
import { Invited } from './Invited.tsx'
import { Forged, OriginFacts } from './Origin.tsx'
import { LeaveAsk } from './LeaveAsk.tsx'
import { Letters, type LettersEvents } from './Letters.tsx'
import type { Body, Contact, Leave, Message } from '../shared/types.ts'

export type Answer = 'reply' | 'all' | 'forward' | 'edit'
export type CardAct = 'star' | 'unread' | 'trash' | 'delete' | 'original' | 'keep' | 'filter' | 'block' | 'unblock' | 'print' | 'print_all' | 'search' | 'left'
type Children = Parameters<typeof Stack>[0]['children']
type MenuItems = Parameters<typeof Menu>[0]['items']
type Props = Omit<LettersEvents, 'on'> & {
  allFirst: boolean
  own: string[]
  message: Message
  last: boolean
  ruled: boolean
  narrow: boolean
  onNeed: (file: string) => void
  answering: boolean
  several: boolean
  printing: Printing | null
  onPrinted: () => void
  marked: string[]
  wanted: string
  onFound: () => void
  teller: Teller
  onAnswer: (answer: Answer) => void
  onAct: (act: CardAct) => void
  onWrite: (address: string) => void
  onFold: () => void
  onSeen: () => void
}

const NAMED = 3
const LISTED = 100
const GIVEN = 60
const HEAD = 120
const givenOf = (name: string) => name.split(',')[1]?.trim() || name
const firstName = (one: Contact) => (one.name === '' ? addressTitle(one.address, GIVEN) : headline(givenOf(one.name).split(' ')[0] ?? one.name, GIVEN))

function Names({ label, people }: { label: string; people: Contact[] }) {
  const t = useT()
  if (people.length === 0) return null
  const named = people.slice(0, LISTED).map((one) => (one.address === '' ? t('nobody') : written(one)))
  const rest = people.length - named.length
  return <Text tone="muted" size="small">{`${label}: ${named.join(', ')}${rest > 0 ? ` ${fill(t('people.further'), { count: count(t, rest) })}` : ''}`}</Text>
}

export function Inset({ narrow, children }: { narrow: boolean; children: Children }) {
  if (narrow) return <Stack gap={3}>{children}</Stack>
  return (
    <Row gap={6}>
      <Text>{''}</Text>
      <Text>{''}</Text>
      <Stack gap={3}>{children}</Stack>
    </Row>
  )
}

export function closedOf(t: Texts, message: Message): ClosedLetter {
  const name = message.mine ? t('me') : nameOf(message.from)
  const draft = message.draft ? t('draft') : ''
  const signs = [message.files ? t('attachments') : '', message.starred ? t('starred') : '']
  return {
    id: message.id,
    face: nameOf(message.from),
    name,
    draft,
    preview: message.preview,
    when: short(t, message.at),
    files: message.files,
    starred: message.starred,
    spoken: [draft, name, full(t, message.at), ...signs, message.preview].filter(Boolean).join(', '),
  }
}

function menuOf(t: Texts, message: Message, last: boolean, several: boolean): MenuItems {
  const items: MenuItems = [
    ...(last ? [] : [{ id: 'fold', label: t('message.fold') }]),
    { id: 'reply', label: t('reply'), icon: 'reply' },
    ...(message.to.length + message.cc.length > 1 ? [{ id: 'all', label: t('reply.all'), icon: 'reply-all' as const }] : []),
    { id: 'forward', label: t('forward'), icon: 'forward' },
    { id: 'unread', label: t('act.unread.from'), icon: 'eye', separator: true },
    { id: message.kind === 'trash' ? 'delete' : 'trash', label: t(message.kind === 'trash' ? 'message.delete' : 'message.trash'), icon: 'trash' },
    { id: 'print', label: t('print'), icon: 'print' },
    ...(several ? [{ id: 'print_all', label: t('print.all') }] : []),
    { id: 'original', label: t('original'), icon: 'file' },
    { id: 'keep', label: t('file.keep'), icon: 'folder' },
  ]
  if (message.mine) return items
  return [
    ...items,
    { id: 'search', label: t('sender.search'), icon: 'search', separator: true },
    { id: 'filter', label: t('sender.filter'), icon: 'filter' },
    { id: message.blocked ? 'unblock' : 'block', label: t(message.blocked ? 'sender.unblock' : 'sender.block'), icon: 'lock' },
  ]
}

function leaveOf(t: Texts, { link, at_once, state }: Leave) {
  if (state === 'waiting' || state === 'done') return { word: leaveSaid(t, link, state), link: '', how: 'said' as const }
  return { word: t(state === 'failed' ? 'leave.failed' : 'unsubscribe'), link, how: at_once && state === '' ? ('ask' as const) : ('page' as const) }
}

function Head({ several, message, own, last, ruled, allFirst, facts, onFacts, onLeave, onAnswer, onAct, onFold, onKey }: Props & { facts: boolean; onFacts: () => void; onLeave: () => void }) {
  const t = useT()
  const { from, mine, body } = message
  const receivers = [...message.to, ...message.cc].map((one) => (own.includes(one.address.toLowerCase()) ? t('me.to') : firstName(one)))
  const named = `${receivers.slice(0, NAMED).join(', ') || t(message.draft ? 'nobody' : 'undisclosed')}${receivers.length > NAMED ? ` +${receivers.length - NAMED}` : ''}`
  const first = allFirst && receivers.length > 1 ? 'all' : 'reply'
  const choose = (id: string) => {
    if (id === 'fold') return onFold()
    if (id === 'reply' || id === 'all' || id === 'forward') return onAnswer(id)
    onAct(id as CardAct)
  }
  const head = {
    face: nameOf(from),
    name: mine ? `${nameOf(from)} (${t('me')})` : nameOf(from),
    address: from.name === '' || message.leaving ? '' : addressTitle(from.address, HEAD),
    when: short(t, message.at),
    to: `${t('to')} ${named}`,
    open: facts,
    leaving: message.leaving ? t('leaving') : '',
    starred: message.starred,
    star: t(message.starred ? 'act.unstar' : 'act.star'),
    answer: t(first === 'all' ? 'reply.all' : 'reply'),
    leave: body?.unsubscribe && !body.origin?.forged && message.kind !== 'spam' ? leaveOf(t, body.unsubscribe) : null,
  }
  return (
    <Row gap={1}>
      <Letters data={{ closed: [], head, line: ruled ? 'above' : '', marked: [] }} on={{ facts: onFacts, star: () => onAct('star'), leave: onLeave, answer: () => onAnswer(first) }} onKey={onKey} />
      <Menu label={t('more')} icon="more" items={menuOf(t, message, last, several)} onChoose={choose} />
    </Row>
  )
}

function Opened({ printing, onPrinted, allFirst, message, body, last, answering, onNeed, marked, wanted, onFound, teller, onAnswer, onAct, onKey, onWrite }: Props & { body: Body }) {
  const t = useT()
  const several = message.to.length + message.cc.length > 1
  const answers = several ? (allFirst ? (['all', 'reply'] as const) : (['reply', 'all'] as const)) : (['reply'] as const)
  return (
    <>
      {body.origin?.forged ? <Forged origin={body.origin} /> : null}
      {body.invitation === null || body.origin?.forged || message.mine || message.kind === 'spam' ? null : <Invited message={message} index={body.invitation} teller={teller} />}
      <Content body={body} printing={printing} marked={marked} onKey={onKey} onWrite={onWrite} onOriginal={() => onAct('original')} onPrinted={onPrinted} />
      <Attachments message={message.id} files={body.files.filter((file) => !file.inside)} onNeed={onNeed} wanted={wanted} onFound={onFound} teller={teller} />
      {last && !answering ? (
        <Row gap={2} wrap>
          {answers.map((answer) => (
            <Button key={answer} variant="outlined" onPress={() => onAnswer(answer)}>{t(answer === 'all' ? 'reply.all' : 'reply')}</Button>
          ))}
          <Button variant="outlined" onPress={() => onAnswer('forward')}>{t('forward')}</Button>
        </Row>
      ) : null}
    </>
  )
}

export function MessageCard(props: Props) {
  const t = useT()
  const { message, narrow, onSeen } = props
  const [facts, setFacts] = useState(false)
  const [leaving, setLeaving] = useState(false)
  const { body } = message
  return (
    <Stack gap={1}>
      <Head {...props} facts={facts} onFacts={() => setFacts(!facts)} onLeave={() => setLeaving(true)} />
      {leaving ? <LeaveAsk name={nameOf(message.from)} message={message.id} link={body?.unsubscribe?.link ?? ''} teller={props.teller} onClose={() => setLeaving(false)} onLeft={() => props.onAct('left')} /> : null}
      <Inset narrow={narrow}>
        {facts && body ? (
          <Stack gap={0}>
            <Names label={t('from')} people={[message.from]} />
            <Names label={t('to')} people={message.to} />
            <Names label="Cc" people={message.cc} />
            <Names label="Bcc" people={body.bcc} />
            <Names label={t('reply.to')} people={body.reply_to} />
            <Text tone="muted" size="small">{full(t, message.at)}</Text>
            {body.origin ? <OriginFacts origin={body.origin} /> : null}
          </Stack>
        ) : null}
        {body ? <Opened {...props} body={body} /> : <Text tone="muted">{t('loading')}</Text>}
        {body && !props.answering ? <WhenVisible onVisible={onSeen}><Text size="small">{''}</Text></WhenVisible> : null}
      </Inset>
    </Stack>
  )
}
