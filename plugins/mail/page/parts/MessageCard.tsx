import { Avatar, Button, IconButton, ListItem, Menu, RichText, Row, Spacer, Stack, StatusChip, Text, useState, useT } from '@a-cloud/ui'
import type { Teller } from '../shared/act.ts'
import { full, short } from '../shared/format.ts'
import { nameOf, written } from '../shared/people.ts'
import { linked } from '../shared/words.ts'
import { Attachments } from './Attachments.tsx'
import { MessageText } from './MessageText.tsx'
import type { Body, Contact, Message } from '../shared/types.ts'

export type Answer = 'reply' | 'all' | 'forward' | 'edit'
export type CardAct = 'star' | 'unread' | 'trash' | 'delete' | 'original' | 'filter' | 'block' | 'unblock' | 'print' | 'search'
const NAMED = 3
const firstName = (one: Contact) => (one.name === '' ? one.address : (one.name.split(' ')[0] ?? one.name))

type Props = { allFirst: boolean; own: string[]; message: Message; last: boolean; withFiles: boolean; teller: Teller; onAnswer: (answer: Answer) => void; onAct: (act: CardAct) => void; onFold: () => void }
type MenuItems = Parameters<typeof Menu>[0]['items']

function Names({ label, people }: { label: string; people: Contact[] }) {
  const t = useT()
  if (people.length === 0) return null
  return <Text tone="muted" size="small">{`${label}: ${people.map((one) => (one.address === '' ? t('nobody') : written(one))).join(', ')}`}</Text>
}

function Inset({ children }: { children: Parameters<typeof Stack>[0]['children'] }) {
  return (
    <Row gap={3}>
      <Text>{''}</Text>
      <Stack gap={3}>{children}</Stack>
    </Row>
  )
}

function Opened({ allFirst, message, body, last, withFiles, teller, onAnswer }: Omit<Props, 'onAct' | 'onFold'> & { body: Body }) {
  const t = useT()
  const several = message.to.length + message.cc.length > 1
  const answers = several ? (allFirst ? (['all', 'reply'] as const) : (['reply', 'all'] as const)) : (['reply'] as const)
  return (
    <Stack gap={3}>
      <MessageText body={body} />
      <Attachments message={message.id} files={body.files} withFiles={withFiles} teller={teller} />
      {last ? (
        <Row gap={2} wrap>
          {answers.map((answer) => (
            <Button key={answer} variant="outlined" onPress={() => onAnswer(answer)}>{t(answer === 'all' ? 'reply.all' : 'reply')}</Button>
          ))}
          <Button variant="outlined" onPress={() => onAnswer('forward')}>{t('forward')}</Button>
        </Row>
      ) : null}
    </Stack>
  )
}

export function Closed({ message, onOpen }: { message: Message; onOpen: () => void }) {
  const t = useT()
  const chips = message.draft ? [{ kind: 'chip' as const, label: t('draft'), signal: 'red' as const }] : []
  return (
    <ListItem
      title={message.mine ? t('me') : nameOf(message.from)}
      description={message.preview}
      meta={short(t, message.at)}
      leading={[{ kind: 'avatar', name: nameOf(message.from) }]}
      trailing={[...chips, ...(message.files ? [{ kind: 'icon' as const, icon: 'paperclip' as const, label: t('attachments') }] : []), ...(message.starred ? [{ kind: 'icon' as const, icon: 'star' as const, label: t('act.star') }] : [])]}
      onPress={onOpen}
    />
  )
}

function menuOf(t: (key: string) => string, message: Message): MenuItems {
  const items: MenuItems = [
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

function Head({ message, own, last, allFirst, facts, onFacts, onAnswer, onAct, onFold }: Omit<Props, 'withFiles' | 'teller'> & { facts: boolean; onFacts: () => void }) {
  const t = useT()
  const { from, mine } = message
  const receivers = [...message.to, ...message.cc].map((one) => (own.includes(one.address.toLowerCase()) ? t('me') : firstName(one)))
  const named = `${receivers.slice(0, NAMED).join(', ') || t('nobody')}${receivers.length > NAMED ? ` +${receivers.length - NAMED}` : ''}`
  const chosen = (id: string) => (['reply', 'all', 'forward'].includes(id) ? onAnswer(id as Answer) : onAct(id as CardAct))
  const first = allFirst && receivers.length > 1 ? 'all' : 'reply'
  return (
    <Row gap={3}>
      <Avatar name={nameOf(from)} />
      <Stack gap={0}>
        <Row gap={2} wrap>
          <Text>{mine ? `${nameOf(from)} (${t('me')})` : nameOf(from)}</Text>
          {from.name === '' ? null : <Text tone="muted" size="small">{from.address}</Text>}
        </Row>
        <Button variant="text" onPress={onFacts}>{`${short(t, message.at)} · ${t('to')} ${named} ${facts ? '▴' : '▾'}`}</Button>
      </Stack>
      <Spacer />
      {message.leaving ? <StatusChip label={t('leaving')} signal="amber" /> : null}
      <IconButton icon="star" label={message.starred ? t('act.unstar') : t('act.star')} pressed={message.starred} onPress={() => onAct('star')} />
      <Button variant="text" onPress={() => onAnswer(first)}>{t(first === 'all' ? 'reply.all' : 'reply')}</Button>
      <Menu label={t('more')} icon="more" items={[...(last ? [] : [{ id: 'fold', label: t('message.fold') }]), ...menuOf(t, message)]} onChoose={(id) => (id === 'fold' ? onFold() : chosen(id))} />
    </Row>
  )
}

export function MessageCard(props: Props) {
  const t = useT()
  const { message } = props
  const [facts, setFacts] = useState(false)
  const { body } = message
  return (
    <Inset>
      <Head {...props} facts={facts} onFacts={() => setFacts(!facts)} />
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
      {body?.unsubscribe ? <RichText label={t('unsubscribe')} value={linked(t('unsubscribe'), body.unsubscribe)} readOnly /> : null}
    </Inset>
  )
}
