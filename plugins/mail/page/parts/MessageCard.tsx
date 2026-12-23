import { Avatar, Button, FilePicker, IconButton, Image, List, ListItem, Menu, RichText, Row, Spacer, Stack, StatusChip, Text, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { full, short, size } from '../shared/format.ts'
import { nameOf, written } from '../shared/people.ts'
import type { Attached, Body, Contact, Message } from '../shared/types.ts'

export type Answer = 'reply' | 'all' | 'forward' | 'edit'
export type CardAct = 'star' | 'unread' | 'trash' | 'delete' | 'original' | 'filter' | 'block' | 'unblock' | 'print' | 'search'
type Props = { allFirst: boolean; message: Message; last: boolean; withFiles: boolean; teller: Teller; onAnswer: (answer: Answer) => void; onAct: (act: CardAct) => void; onFold: () => void }
type MenuItems = Parameters<typeof Menu>[0]['items']

function Names({ label, people }: { label: string; people: Contact[] }) {
  const t = useT()
  if (people.length === 0) return null
  return <Text tone="muted" size="small">{`${label}: ${people.map((one) => (one.address === '' ? t('nobody') : written(one))).join(', ')}`}</Text>
}

function Files({ message, body, withFiles, teller }: { message: Message; body: Body; withFiles: boolean; teller: Teller }) {
  const t = useT()
  const [keeping, setKeeping] = useState<Attached | null>(null)
  if (body.files.length === 0) return null
  const keep = async (folder: number) => {
    if (keeping && (await teller.ask('post', post('/keep'), { message: message.id, index: keeping.index, folder: String(folder) })) !== null) teller.say(t('file.kept'))
    setKeeping(null)
  }
  const pictures = withFiles ? body.files.filter((file) => file.picture) : []
  return (
    <Stack gap={2}>
      {pictures.map((file) => (
        <Image key={file.key} file={`${file.key}-picture`} alt={file.name} />
      ))}
      <List label={t('attachments')}>
        {body.files.map((file) => (
          <ListItem
            key={file.key}
            title={file.name || t('file.unnamed')}
            description={size(t, file.size)}
            leading={[{ kind: 'icon', icon: 'paperclip', label: t('attachments') }]}
            file={withFiles ? file.key : undefined}
            actions={[{ id: 'keep', icon: 'folder', label: t('file.keep') }]}
            onAction={() => setKeeping(file)}
          />
        ))}
      </List>
      <FilePicker label={t('file.keep')} open={keeping !== null} kind="folder" write onChoose={({ id }) => void keep(id)} onClose={() => setKeeping(null)} />
    </Stack>
  )
}

function Opened({ allFirst, message, body, last, withFiles, teller, onAnswer }: Omit<Props, 'onAct' | 'onFold'> & { body: Body }) {
  const t = useT()
  const [all, setAll] = useState(false)
  const several = message.to.length + message.cc.length > 1
  const answers = several ? (allFirst ? (['all', 'reply'] as const) : (['reply', 'all'] as const)) : (['reply'] as const)
  return (
    <Stack gap={3}>
      <RichText label={t('message')} value={body.text} readOnly />
      {body.trimmed ? <Button variant="text" onPress={() => setAll(!all)}>{all ? t('quote.hide') : t('quote.show')}</Button> : null}
      {all && body.trimmed ? <RichText label={t('quote')} value={body.trimmed} readOnly /> : null}
      {body.cut ? <Text tone="muted" size="small">{t('message.cut')}</Text> : null}
      <Files message={message} body={body} withFiles={withFiles} teller={teller} />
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
    <List>
      <ListItem
        title={message.mine ? t('me') : nameOf(message.from)}
        description={message.preview}
        meta={short(t, message.at)}
        leading={[{ kind: 'avatar', name: nameOf(message.from) }]}
        trailing={[...chips, ...(message.files ? [{ kind: 'icon' as const, icon: 'paperclip' as const, label: t('attachments') }] : []), ...(message.starred ? [{ kind: 'icon' as const, icon: 'star' as const, label: t('act.star') }] : [])]}
        onPress={onOpen}
      />
    </List>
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

export function MessageCard(props: Props) {
  const t = useT()
  const { message, onAnswer, onAct, onFold } = props
  const [facts, setFacts] = useState(false)
  const { body } = message
  const chosen = (id: string) => (['reply', 'all', 'forward'].includes(id) ? onAnswer(id as Answer) : onAct(id as CardAct))
  const receivers = [...message.to, ...message.cc].map((one) => nameOf(one)).join(', ')
  return (
    <Stack gap={3}>
      <Row gap={2}>
        <Avatar name={nameOf(message.from)} />
        <Stack gap={0}>
          <Text>{message.mine ? `${nameOf(message.from)} (${t('me')})` : nameOf(message.from)}</Text>
          <Text tone="muted" size="small">{`${t('to')} ${receivers || t('nobody')} · ${full(t, message.at)}`}</Text>
        </Stack>
        <Spacer />
        {message.leaving ? <StatusChip label={t('leaving')} signal="amber" /> : null}
        <IconButton icon="star" label={message.starred ? t('act.unstar') : t('act.star')} pressed={message.starred} onPress={() => onAct('star')} />
        <Menu label={t('more')} icon="more" items={[{ id: 'facts', label: facts ? t('facts.hide') : t('facts.show') }, ...(props.last ? [] : [{ id: 'fold', label: t('message.fold') }]), ...menuOf(t, message)]} onChoose={(id) => (id === 'facts' ? setFacts(!facts) : id === 'fold' ? onFold() : chosen(id))} />
      </Row>
      {facts && body ? (
        <Stack gap={0}>
          <Names label={t('from')} people={[message.from]} />
          <Names label={t('to')} people={message.to} />
          <Names label="Cc" people={message.cc} />
          <Names label="Bcc" people={body.bcc} />
          <Names label={t('reply.to')} people={body.reply_to} />
        </Stack>
      ) : null}
      {body ? <Opened {...props} body={body} /> : <Text tone="muted">{t('loading')}</Text>}
      {body?.unsubscribe ? <RichText label={t('unsubscribe')} value={link(t('unsubscribe'), body.unsubscribe)} readOnly /> : null}
      {body && body.files.length > 0 && !props.withFiles ? <FilesHint /> : null}
    </Stack>
  )
}

function FilesHint() {
  const t = useT()
  return <Text tone="muted" size="small">{t('files.loading')}</Text>
}

function link(words: string, href: string): Body['text'] {
  return { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: words, marks: [{ type: 'link', attrs: { href } }] }] }] } as Body['text']
}

