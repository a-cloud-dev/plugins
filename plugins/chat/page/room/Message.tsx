import { Avatar, Button, FileLink, Form, IconButton, Image, Menu, RichText, Row, Stack, Tag, Text, TextField, ToggleChip, useState, useT } from '@a-cloud/ui'
import { post, type MessageView } from '../generated.ts'
import { newKey, type Act } from '../shared/act.ts'
import { timeOf } from '../shared/clock.ts'
import { QUICK, withEmoji } from '../shared/emoji.ts'
import type { Line } from '../shared/feed.ts'
import { docOf, isFormatted } from '../shared/markup.ts'
import { pathOf } from '../shared/rooms.ts'

export type Wish = 'emoji' | 'remind' | 'forward' | 'delete' | 'quote' | 'unread'
export type Doing = {
  act: Act
  me: string
  names: string[]
  canSend: boolean
  canManage: boolean
  inThread: boolean
  onThread: (root: string) => void
  onWish: (wish: Wish, message: MessageView) => void
}

const size = (bytes: number): string => (bytes >= 1_048_576 ? `${(bytes / 1_048_576).toFixed(1)} MB` : `${Math.max(1, Math.round(bytes / 1024))} KB`)

export function Words({ text, names }: { text: string; names: readonly string[] }) {
  if (isFormatted(text)) return <RichText label="" readOnly value={docOf(text, { people: names })} />
  return (
    <Stack gap={0}>
      {text.split('\n').map((row, at) => <Text key={at}>{row === '' ? '\u00a0' : row}</Text>)}
    </Stack>
  )
}

function Attached({ message }: { message: MessageView }) {
  const { file } = message
  if (!file) return null
  const isPicture = message.kind === 'image' || file.media_type.startsWith('image/')
  return (
    <Stack gap={1}>
      {isPicture ? <Image file={`i:${file.address}`} alt={file.name} /> : null}
      <FileLink label={file.size > 0 ? `${file.name} · ${size(file.size)}` : file.name} file={`d:${file.address}`} />
    </Stack>
  )
}

function Reactions({ message, doing }: { message: MessageView; doing: Doing }) {
  if (message.reactions.length === 0) return null
  const react = (reaction: string) => void doing.act.run(post(`/c/${message.room}/react`), { event: message.id, reaction, key: newKey() })
  return (
    <Row gap={1} wrap>
      {message.reactions.map((given) => {
        const names = given.names.slice(0, 3).join(', ')
        return <ToggleChip key={given.key} label={`${given.key} ${given.count} · ${names}${given.names.length > 3 ? ' …' : ''}`} pressed={given.mine !== null} onChange={() => react(given.key)} />
      })}
    </Row>
  )
}

function Editing({ message, act, onClose }: { message: MessageView; act: Act; onClose: () => void }) {
  const t = useT()
  const [text, setText] = useState(message.text)
  const [problem, setProblem] = useState('')
  const save = async () => {
    const { ok, reason } = await act.ask(post(`/c/${message.room}/edit`), { event: message.id, text: withEmoji(text), key: newKey() })
    if (ok) onClose()
    else setProblem(reason)
  }
  return (
    <Form label={t('message.edit')} onSubmit={() => void save()}>
      <TextField label={t('message.edit')} value={text} onChange={setText} multiline={message.text.includes('\n')} error={problem === '' ? undefined : problem} autoFocus />
      <Row gap={2}>
        <Button type="submit" variant="filled">{t('save')}</Button>
        <Button onPress={onClose}>{t('cancel')}</Button>
      </Row>
    </Form>
  )
}

function Doings({ message, doing, onEdit }: { message: MessageView; doing: Doing; onEdit: () => void }) {
  const t = useT()
  const { act, canSend, canManage, inThread } = doing
  const at = `/c/${message.room}` as const
  const root = message.thread ?? message.id
  const choose = (id: string) => {
    if (QUICK.includes(id)) void act.run(post(`${at}/react`), { event: message.id, reaction: id, key: newKey() })
    else if (id === 'thread') doing.onThread(root)
    else if (id === 'edit') onEdit()
    else if (id === 'save') void act.run(post(`${at}/save`), { event: message.id, on: !message.saved }, t(message.saved ? 'save.off' : 'save.on'))
    else if (id === 'pin') void act.run(post(`${at}/pin`), { event: message.id, on: !message.pinned }, t(message.pinned ? 'pin.off' : 'pin.on'))
    else if (id !== 'link') doing.onWish(id as Wish, message)
  }
  const items = [
    ...(canSend ? QUICK.slice(0, 4).map((sign) => ({ id: sign, label: `${sign} ${t(`react.${QUICK.indexOf(sign)}`)}` })) : []),
    ...(canSend ? [{ id: 'emoji', label: t('react.more') }] : []),
    ...(canSend && !inThread ? [{ id: 'thread', label: t('thread.answer'), icon: 'comment' as const, separator: true }] : []),
    ...(canSend ? [{ id: 'quote', label: t('quote.answer'), separator: inThread }] : []),
    { id: 'forward', label: t('forward'), icon: 'open' as const },
    { id: 'save', label: t(message.saved ? 'save.undo' : 'save.do'), icon: 'bookmark' as const, separator: true },
    { id: 'remind', label: t('remind.do'), icon: 'clock' as const },
    { id: 'unread', label: t('unread.do'), icon: 'eye' as const },
    ...(canSend ? [{ id: 'pin', label: t(message.pinned ? 'pin.undo' : 'pin.do'), icon: 'flag' as const }] : []),
    { id: 'link', label: t('message.link'), icon: 'link' as const, copy: pathOf(message.room, { at: message.thread ?? message.id, thread: message.thread }) },
    ...(message.mine && message.file === null && canSend ? [{ id: 'edit', label: t('message.edit'), icon: 'edit' as const, separator: true }] : []),
    ...(message.mine || canManage ? [{ id: 'delete', label: t('message.delete'), icon: 'trash' as const, danger: true, separator: !message.mine }] : []),
  ]
  return (
    <Row gap={0}>
      {inThread || !canSend ? null : <IconButton icon="comment" label={message.replies > 0 ? t('thread.open') : t('thread.answer')} count={message.replies > 0 ? message.replies : undefined} onPress={() => doing.onThread(root)} />}
      <Menu label={t('message.more')} icon="more" items={items} onChoose={choose} />
    </Row>
  )
}

function Head({ message }: { message: MessageView }) {
  const t = useT()
  return (
    <Row gap={2}>
      <Avatar name={message.name} showName />
      <Text tone="subtle" size="small">{timeOf(message.at, t('locale'))}</Text>
    </Row>
  )
}

function Body({ message, doing }: { message: MessageView; doing: Doing }) {
  const t = useT()
  if (message.kind === 'deleted') return <Text tone="subtle">{t('message.deleted')}</Text>
  if (message.kind === 'encrypted') return <Text tone="subtle">{t('message.encrypted')}</Text>
  const names = message.kind === 'emote' ? `${message.name} ${message.text}` : message.text
  return (
    <Stack gap={1}>
      {message.quote ? <Text tone="muted" size="small">{`↳ ${message.quote.name}: ${message.quote.words || t('message.deleted')}`}</Text> : null}
      {names === '' ? null : <Words text={names} names={doing.names} />}
      <Attached message={message} />
      {message.edited || message.saved || message.pinned ? (
        <Row gap={2}>
          {message.saved ? <Tag label={t('save.is')} icon="bookmark" /> : null}
          {message.pinned ? <Tag label={t('pin.is')} icon="flag" /> : null}
          {message.edited ? <Text tone="subtle" size="small">{t('message.edited')}</Text> : null}
        </Row>
      ) : null}
      <Reactions message={message} doing={doing} />
    </Stack>
  )
}

export function Happened({ message }: { message: MessageView }) {
  const t = useT()
  const told = t(`event.${message.kind}`).replace('{name}', message.name).replace('{about}', message.about)
  return <Text tone="subtle" size="small">{`${told} · ${timeOf(message.at, t('locale'))}`}</Text>
}

export function Message({ line, doing }: { line: Line; doing: Doing }) {
  const [editing, setEditing] = useState(false)
  const { message } = line
  const isQuiet = message.kind === 'deleted' || message.kind === 'encrypted'
  return (
    <Stack gap={0}>
      {line.head ? <Head message={message} /> : null}
      {editing ? (
        <Editing message={message} act={doing.act} onClose={() => setEditing(false)} />
      ) : (
        <Row align="between" gap={2}>
          <Body message={message} doing={doing} />
          {isQuiet && message.replies === 0 ? null : <Doings message={message} doing={doing} onEdit={() => setEditing(true)} />}
        </Row>
      )}
    </Stack>
  )
}
