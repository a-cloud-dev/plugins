import { Menu, RichText, Row, Stack, Text, Button, WhenVisible, useState, useT } from '@a-cloud/ui'
import type { ClosedLetter } from '../../surface/list/types.ts'
import type { Teller } from '../shared/act.ts'
import { full, short, type Texts } from '../shared/format.ts'
import { nameOf, written } from '../shared/people.ts'
import { linked } from '../shared/words.ts'
import { Attachments } from './Attachments.tsx'
import { Letters, type LettersEvents } from './Letters.tsx'
import { MessageText } from './MessageText.tsx'
import type { Body, Contact, Message } from '../shared/types.ts'

export type Answer = 'reply' | 'all' | 'forward' | 'edit'
export type CardAct = 'star' | 'unread' | 'trash' | 'delete' | 'original' | 'filter' | 'block' | 'unblock' | 'print' | 'search'
type Children = Parameters<typeof Stack>[0]['children']
type MenuItems = Parameters<typeof Menu>[0]['items']
type Props = Omit<LettersEvents, 'on'> & {
  allFirst: boolean
  own: string[]
  message: Message
  last: boolean
  ruled: boolean
  narrow: boolean
  withFiles: boolean
  answering: boolean
  teller: Teller
  onAnswer: (answer: Answer) => void
  onAct: (act: CardAct) => void
  onFold: () => void
  onSeen: () => void
}

const NAMED = 3
const firstName = (one: Contact) => (one.name === '' ? one.address : (one.name.split(' ')[0] ?? one.name))

function Names({ label, people }: { label: string; people: Contact[] }) {
  const t = useT()
  if (people.length === 0) return null
  return <Text tone="muted" size="small">{`${label}: ${people.map((one) => (one.address === '' ? t('nobody') : written(one))).join(', ')}`}</Text>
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

function menuOf(t: Texts, message: Message, last: boolean): MenuItems {
  const items: MenuItems = [
    ...(last ? [] : [{ id: 'fold', label: t('message.fold') }]),
    { id: 'reply', label: t('reply') },
    { id: 'all', label: t('reply.all') },
    { id: 'forward', label: t('forward') },
    { id: 'unread', label: t('act.unread.from'), icon: 'eye', separator: true },
    { id: message.kind === 'trash' ? 'delete' : 'trash', label: t(message.kind === 'trash' ? 'message.delete' : 'message.trash'), icon: 'trash' },
    { id: 'original', label: t('original'), icon: 'file' },
  ]
  if (message.mine) return items
  return [
    ...items,
    { id: 'search', label: t('sender.search'), icon: 'search', separator: true },
    { id: 'filter', label: t('sender.filter'), icon: 'filter' },
    { id: message.blocked ? 'unblock' : 'block', label: t(message.blocked ? 'sender.unblock' : 'sender.block'), icon: 'lock' },
  ]
}

function Head({ message, own, last, ruled, allFirst, facts, onFacts, onAnswer, onAct, onFold, onKey, onWidth }: Props & { facts: boolean; onFacts: () => void }) {
  const t = useT()
  const { from, mine } = message
  const receivers = [...message.to, ...message.cc].map((one) => (own.includes(one.address.toLowerCase()) ? t('me') : firstName(one)))
  const named = `${receivers.slice(0, NAMED).join(', ') || t('nobody')}${receivers.length > NAMED ? ` +${receivers.length - NAMED}` : ''}`
  const first = allFirst && receivers.length > 1 ? 'all' : 'reply'
  const choose = (id: string) => {
    if (id === 'fold') return onFold()
    if (id === 'reply' || id === 'all' || id === 'forward') return onAnswer(id)
    onAct(id as CardAct)
  }
  const head = {
    face: nameOf(from),
    name: mine ? `${nameOf(from)} (${t('me')})` : nameOf(from),
    address: from.name === '' ? '' : from.address,
    when: short(t, message.at),
    to: `${t('to')} ${named}`,
    open: facts,
    leaving: message.leaving ? t('leaving') : '',
    starred: message.starred,
    star: t(message.starred ? 'act.unstar' : 'act.star'),
    answer: t(first === 'all' ? 'reply.all' : 'reply'),
  }
  return (
    <Row gap={1}>
      <Letters data={{ top: null, closed: [], head, line: ruled ? 'above' : '' }} on={{ facts: onFacts, star: () => onAct('star'), answer: () => onAnswer(first) }} onKey={onKey} onWidth={onWidth} />
      <Menu label={t('more')} icon="more" items={menuOf(t, message, last)} onChoose={choose} />
    </Row>
  )
}

function Opened({ allFirst, message, body, last, answering, withFiles, teller, onAnswer }: Props & { body: Body }) {
  const t = useT()
  const several = message.to.length + message.cc.length > 1
  const answers = several ? (allFirst ? (['all', 'reply'] as const) : (['reply', 'all'] as const)) : (['reply'] as const)
  return (
    <>
      <MessageText body={body} />
      <Attachments message={message.id} files={body.files} withFiles={withFiles} teller={teller} />
      {body.unsubscribe ? <RichText label={t('unsubscribe')} value={linked(t('unsubscribe'), body.unsubscribe)} readOnly /> : null}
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
  const { body } = message
  return (
    <Stack gap={1}>
      <Head {...props} facts={facts} onFacts={() => setFacts(!facts)} />
      <Inset narrow={narrow}>
        {facts && body ? (
          <Stack gap={0}>
            <Names label={t('from')} people={[message.from]} />
            <Names label={t('to')} people={message.to} />
            <Names label="Cc" people={message.cc} />
            <Names label="Bcc" people={body.bcc} />
            <Names label={t('reply.to')} people={body.reply_to} />
            <Text tone="muted" size="small">{full(t, message.at)}</Text>
          </Stack>
        ) : null}
        {body ? <Opened {...props} body={body} /> : <Text tone="muted">{t('loading')}</Text>}
        {body && !props.answering ? <WhenVisible onVisible={onSeen}><Text size="small">{''}</Text></WhenVisible> : null}
      </Inset>
    </Stack>
  )
}
