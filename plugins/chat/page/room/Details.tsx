import { Button, Form, IconButton, List, ListItem, Row, Section, Select, SidePanel, Stack, Switch, Tabs, Text, TextField, useState, useT, type Mark } from '@a-cloud/ui'
import { Members } from './Members.tsx'
import { ChangeMeeting } from '../dialogs/ChangeMeeting.tsx'
import { CancelMeeting } from '../dialogs/CancelMeeting.tsx'
import { post, remove, type MemberView, type Talk } from '../generated.ts'
import { newKey, talkTo, type Act, type Outcome } from '../shared/act.ts'
import { whenOf } from '../shared/clock.ts'
import { wordsOf } from '../shared/carried.ts'
import { choicesOf, doingOf, notifyOf, placedOf, type Placed } from '../shared/more.ts'
import { isChannel, pathOf, titleOf } from '../shared/rooms.ts'
import { presenceText, SIGNAL_OF, statusText } from '../shared/status.ts'

type Props = { data: Talk; me: string; panel: string; act: Act; onClose: () => void }

function Pins({ data: { room, head, pins }, act }: Props) {
  const t = useT()
  const [title, setTitle] = useState('')
  const [address, setAddress] = useState('')
  const at = `/c/${room.id}` as const
  const add = async () => {
    const full = /^https?:\/\//.test(address.trim()) ? address : `https://${address.trim()}`
    if (!(await act.run(post(`${at}/bookmarks`), { title, address: full }))) return
    setTitle('')
    setAddress('')
  }
  return (
    <Stack gap={4}>
      <Section title={t('pin.all')}>
        <List label={t('pin.all')} empty={t('pin.none')}>
          {pins.map((message) => (
            <ListItem
              key={message.id}
              title={wordsOf(message, t)}
              description={`${message.name} · ${whenOf(message.at, t('locale'))}`}
              to={pathOf(room.id, { at: message.thread ?? message.id, thread: message.thread })}
              actions={head.can_begin ? [{ id: 'unpin', icon: 'close', label: t('pin.undo') }] : undefined}
              onAction={() => void act.run(post(`${at}/pin`), { event: message.id, on: false })}
            />
          ))}
        </List>
      </Section>
      <Section title={t('bookmark.all')}>
        <List label={t('bookmark.all')} empty={t('bookmark.none')}>
          {head.bookmarks.map((mark) => (
            <ListItem key={mark.id} title={mark.title} description={mark.address} {...(mark.address.startsWith('https://') ? { to: mark.address } : { copy: mark.address })} leading={[{ kind: 'icon', icon: 'link', label: t('bookmark.one') }]} actions={head.can_begin ? [{ id: 'drop', icon: 'trash', label: t('bookmark.remove') }] : undefined} onAction={() => void act.drop(remove(`${at}/bookmarks/${mark.id}`))} />
          ))}
        </List>
        {head.can_begin ? (
          <Form label={t('bookmark.add')} onSubmit={() => void add()}>
            <TextField label={t('bookmark.address')} value={address} onChange={setAddress} placeholder="https://" />
            <TextField label={t('bookmark.title')} value={title} onChange={setTitle} maxLength={60} />
            <Button type="submit" disabled={address.trim() === ''}>{t('bookmark.add')}</Button>
          </Form>
        ) : null}
      </Section>
    </Stack>
  )
}

function Mine({ placed, act }: { placed: Placed; act: Act }) {
  const t = useT()
  const change = (id: string) => {
    const doing = doingOf(id, placed)
    if (doing) void act.run(post(doing.path), doing.input, t(doing.done ?? 'saved'))
  }
  const sorted = choicesOf(placed, t)
  return (
    <>
      <Select label={t('notify.title')} value={`notify:${placed.notify}`} options={notifyOf(placed, t).map(({ id, label }) => ({ value: id, label }))} onChange={change} />
      {placed.isChannel || placed.shelves.length === 0 ? null : <Select label={t('shelf.title')} value={sorted.value} options={sorted.options} onChange={change} />}
    </>
  )
}

function About({ data: { frame, room, head, planned_by_me, call, meeting }, act }: Props) {
  const t = useT()
  const [leaving, setLeaving] = useState(false)
  const [asked, ask] = useState<'change' | 'cancel' | null>(null)
  const at = `/c/${room.id}` as const
  const change = (input: object) => void act.run(post(`${at}/settings`), input, t('saved'))
  const leave = async () => {
    if (await act.run(post(`${at}/leave`))) act.go('/')
  }
  return (
    <Stack gap={4}>
      {head.can_manage && isChannel(room) ? (
        <>
          <TextField label={t('channel.name')} value={room.name} onCommit={(name) => change({ name })} maxLength={80} />
          <TextField label={t('channel.topic')} value={head.topic} onCommit={(topic) => change({ topic })} maxLength={250} />
          <Switch label={t(room.team === null ? 'channel.listed' : 'channel.forTeam')} checked={room.listed} disabled={room.general} onChange={(listed) => change({ listed })} />
          <Switch label={t('channel.posts')} checked={room.posts} onChange={(posts) => change({ posts })} />
          <Switch label={t('channel.led')} checked={head.led} onChange={(led) => change({ led })} />
        </>
      ) : head.can_manage && room.kind === 'group' ? (
        <TextField label={t('group.name')} value={room.name} onCommit={(name) => change({ name })} maxLength={80} />
      ) : (
        <Text tone={head.topic === '' ? 'muted' : undefined}>{head.topic === '' ? t('channel.noTopic') : head.topic}</Text>
      )}
      <Mine placed={placedOf(room, head, frame)} act={act} />
      {room.team === null ? null : <Button onPress={() => act.go(`/teams/${room.team}`)}>{t('team.about')}</Button>}
      {call === null ? null : <Text>{`${t('call.running')}: ${call.seats.filter((seat) => seat.here).map((seat) => seat.name).join(', ')}`}</Text>}
      <Row gap={2} wrap>
        <IconButton icon="link" label={t('channel.link')} copy={pathOf(room.id)} />
        {meeting === null ? null : <IconButton icon="calendar" label={t('meeting.link')} copy={`/join/${meeting}`} />}
        {planned_by_me ? <Button onPress={() => ask('change')}>{t('meeting.change')}</Button> : null}
        {planned_by_me ? <Button onPress={() => ask('cancel')}>{t('meeting.cancel')}</Button> : null}
        {leaving ? <Button variant="danger" onPress={() => void leave()}>{t('channel.leaveSure')}</Button> : <Button onPress={() => setLeaving(true)}>{t(room.kind === 'channel' ? 'channel.leave' : 'chat.leave')}</Button>}
      </Row>
      {asked === 'change' ? <ChangeMeeting room={room.id} act={act} onClose={() => ask(null)} /> : null}
      {asked === 'cancel' ? <CancelMeeting ending={{ room: room.id, title: titleOf(room, t('room.nameless')) }} act={act} onClose={() => ask(null)} /> : null}
    </Stack>
  )
}

export function Details(props: Props) {
  const t = useT()
  const { data: { room } } = props
  const isDirect = room.kind === 'direct'
  const panel = isDirect && props.panel === 'about' ? 'members' : props.panel
  const tabs = (['members', 'pins', 'about'] as const).filter((id) => !(isDirect && id === 'about')).map((id) => ({ id, label: t(`panel.${id}`), to: pathOf(room.id, { panel: id }) }))
  return (
    <SidePanel label={titleOf(room, t('room.nameless'))} linked onClose={props.onClose}>
      <Tabs label={t('panel.title')} items={tabs} active={panel} />
      {panel === 'members' ? <Members {...props} /> : panel === 'pins' ? <Pins {...props} /> : <About {...props} />}
    </SidePanel>
  )
}
