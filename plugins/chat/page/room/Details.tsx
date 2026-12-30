import { Button, Form, IconButton, List, ListItem, Row, Section, Select, SidePanel, Stack, Switch, Tabs, Text, TextField, useState, useT, type Mark } from '@a-cloud/ui'
import { ChangeMeeting } from '../dialogs/ChangeMeeting.tsx'
import { CancelMeeting } from '../dialogs/CancelMeeting.tsx'
import { post, remove, type MemberView, type Talk } from '../generated.ts'
import { newKey, talkTo, type Act, type Outcome } from '../shared/act.ts'
import { whenOf } from '../shared/clock.ts'
import { PeoplePicker, type Chosen } from '../shared/PeoplePicker.tsx'
import { wordsOf } from '../shared/carried.ts'
import { choicesOf, doingOf, notifyOf, placedOf, type Placed } from '../shared/more.ts'
import { isChannel, pathOf, titleOf } from '../shared/rooms.ts'
import { presenceText, SIGNAL_OF, statusText } from '../shared/status.ts'

type Props = { data: Talk; me: string; panel: string; act: Act; onClose: () => void }

const marksOf = (member: MemberView, t: (key: string) => string): Mark[] => [
  ...(member.membership === 'invite' ? [{ kind: 'tag' as const, label: t('member.invited') }] : []),
  ...(member.role === 'member' ? [] : [{ kind: 'tag' as const, label: t(`role.${member.role}`), signal: 'blue' as const }]),
  ...(presenceText(member.status, t) === '' ? [] : [{ kind: 'chip' as const, label: presenceText(member.status, t), signal: SIGNAL_OF[member.status.presence] }]),
]

function Members({ data: { room, head }, me, act }: Props) {
  const t = useT()
  const [people, setPeople] = useState<Chosen[]>([])
  const [past, setPast] = useState(false)
  const at = `/c/${room.id}` as const
  const shown = head.members.filter((member) => member.membership === 'join' || member.membership === 'invite')
  const other = room.kind === 'direct' ? shown.find((member) => member.person !== me && member.person !== '') : undefined
  const choose = (member: MemberView, id: string) => {
    if (id === 'talk') void talkTo(act, member.person)
    else if (id === 'expel') void act.run(post(`${at}/expel`), { person: member.person }, t('member.removed'))
    else void act.run(post(`${at}/role`), { person: member.person, role: member.role === 'member' ? 'moderator' : 'member' })
  }
  const actionsOf = (member: MemberView) => [
    { id: 'talk', icon: 'comment' as const, label: t('member.talk') },
    ...(head.can_manage && member.role !== 'admin' ? [{ id: 'role', icon: 'star' as const, label: t(member.role === 'member' ? 'member.raise' : 'member.lower') }, { id: 'expel', icon: 'close' as const, label: t('member.remove'), danger: true }] : []),
  ]
  const invite = async () => {
    if (room.kind === 'direct') {
      const { ok, value, reason } = await act.ask<Outcome>(post('/talk'), { people: [...shown.map((member) => member.person).filter((person) => person !== me && person !== ''), ...people.map((person) => person.id)], key: newKey() })
      if (!ok) return act.say(reason)
      if (value?.go) act.go(value.go)
      return
    }
    if (await act.run(post(`${at}/invite`), { people: people.map((person) => person.id), past }, t('member.asked'))) setPeople([])
  }
  return (
    <Stack gap={3}>
      {head.can_invite ? (
        <Stack gap={2}>
          <PeoplePicker label={t('member.add')} chosen={people} onChange={setPeople} without={shown.map((member) => member.person)} act={act} />
          {people.length > 0 && (room.kind === 'group' || room.kind === 'meeting') ? <Switch label={t('member.past')} checked={past} onChange={setPast} /> : null}
          {people.length > 0 ? <Button variant="filled" onPress={() => void invite()}>{t(room.kind === 'direct' ? 'people.group' : 'member.invite')}</Button> : null}
        </Stack>
      ) : null}
      {other && (head.lookout || other.status.presence !== 'available') ? (
        <Switch label={t('member.lookout').replace('{name}', other.name)} checked={head.lookout} onChange={(on) => void act.run(post(`${at}/lookout`), { on })} />
      ) : null}
      {head.members.length < head.people ? <Text tone="muted">{t('panel.membersPart').replace('{some}', String(head.members.length)).replace('{all}', String(head.people))}</Text> : null}
      <List label={t('panel.members')}>
        {shown.map((member) => (
          <ListItem
            key={member.person || member.name}
            title={member.person === me ? `${member.name} (${t('you')})` : member.name}
            description={statusText(member.status) || undefined}
            leading={[{ kind: 'avatar', name: member.name }]}
            trailing={marksOf(room.kind === 'direct' ? { ...member, role: 'member' } : member, t)}
            actions={member.person === me || member.person === '' ? undefined : actionsOf(member)}
            onAction={(id) => choose(member, id)}
          />
        ))}
      </List>
    </Stack>
  )
}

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
