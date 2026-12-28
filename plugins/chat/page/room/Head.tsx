import { AppHeader, Avatar, Button, IconButton, Menu, Row, Spacer, Tabs, Text, useNarrow, useT, useVisit } from '@a-cloud/ui'
import { post, type Frame, type Talk } from '../generated.ts'
import type { Act } from '../shared/act.ts'
import { startCall } from '../shared/keys.ts'
import { doingOf, notifyOf, placedOf, shelvesOf, starOf } from '../shared/more.ts'
import { Lock } from './Lock.tsx'
import { calledOf, isChannel, isOwn, pathOf } from '../shared/rooms.ts'
import { presenceText, statusText } from '../shared/status.ts'

type Props = { data: Talk; frame: Frame; act: Act; onHere: () => void; onNewKey: () => void; station: string }
type Menus = Parameters<typeof Menu>[0]['items']

const MOST_FACES = 3
const MOST_LETTERS = 32
const PAGE_LETTERS = 16

const short = (text: string, most: number): string => (text.length > most ? `${text.slice(0, most)}…` : text)

function facesOf({ room, head }: Talk, frame: Frame): string[] {
  if (isChannel(room)) return [frame.teams.find((team) => team.id === room.team)?.name || room.name]
  const others = head.members.filter((member) => member.membership === 'join' && member.person !== frame.me).map((member) => member.name)
  return room.kind === 'group' && others.length > 1 ? others.slice(0, MOST_FACES) : [room.name]
}

function stateOf({ room, head }: Talk, frame: Frame, t: (key: string) => string): string {
  const other = room.kind === 'direct' ? head.members.find((member) => member.person !== frame.me) : undefined
  if (!other) return ''
  return short([presenceText(other.status, t), statusText(other.status)].filter((part) => part !== '').join(' · '), MOST_LETTERS)
}

const hereIn = ({ call }: Talk): number => call?.seats.filter((seat) => seat.here).length ?? 0

function Calling({ data, frame, act }: Pick<Props, 'data' | 'frame' | 'act'>) {
  const t = useT()
  const { room, head } = data
  const here = hereIn(data)
  const join = () => act.go(`/call/${room.id}`)
  if (here > 0) return <Button variant="filled" onPress={join}>{`${t('call.join')} · ${here}`}</Button>
  if (!head.can_send || !head.can_begin || isOwn(room, frame.name)) return null
  if (room.kind === 'meeting') return <Button variant="filled" onPress={join}>{t('call.join')}</Button>
  return <IconButton icon="phone" label={t('meeting.meetNow')} onPress={isChannel(room) ? join : () => void startCall(act, room.id)} />
}

function Tools({ data, frame, act, onHere }: Omit<Props, 'onNewKey' | 'station'>) {
  const t = useT()
  const visit = useVisit()
  const { room, head, meeting } = data
  const placed = placedOf(room, head, frame)
  const open = (panel: string) => void visit('get', pathOf(room.id, { at: data.at, list: data.list, thread: data.thread?.root, panel: data.panel === panel ? null : panel }), undefined, { background: true })
  const items: Menus = [
    { id: 'about', label: t('panel.about'), icon: 'settings' },
    starOf(placed, t),
    { id: 'search', label: t('keys.searchHere'), icon: 'search' },
    { id: 'link', label: t('channel.link'), icon: 'link', copy: pathOf(room.id) },
    ...(meeting === null ? [] : [{ id: 'invite', label: t('meeting.link'), icon: 'calendar' as const, copy: `/join/${meeting}` }]),
    ...notifyOf(placed, t),
    ...shelvesOf(placed, t),
    { id: 'pins', label: t('panel.pins'), icon: 'bookmark', separator: true },
  ]
  const choose = (id: string) => {
    const doing = doingOf(id, placed)
    if (doing) void act.run(post(doing.path), doing.input, doing.done && t(doing.done))
    else if (id === 'search') onHere()
    else if (id === 'about' || id === 'pins') open(id)
  }
  const count = head.members.filter((member) => member.membership === 'join').length
  return (
    <>
      <IconButton icon="people" label={t('panel.members')} count={count} pressed={data.panel === 'members'} onPress={() => open('members')} />
      <Menu icon="more" label={t('more')} items={items} onChoose={choose} />
    </>
  )
}

function Views({ data }: { data: Talk }) {
  const t = useT()
  const isNarrow = useNarrow()
  const visit = useVisit()
  const { room, head } = data
  const [page, ...others] = head.bookmarks
  const show = (panel: string | null) => void visit('get', pathOf(room.id, { list: data.list, panel }), undefined, { background: true })
  return (
    <>
      <Tabs label={t('tabs.title')} active={data.files ? 'files' : 'chat'} onChange={(id) => show(id === 'files' ? id : null)} items={[{ id: 'chat', label: t(room.posts ? 'tabs.posts' : 'tabs.chat') }, { id: 'files', label: t('tabs.files') }]} />
      {page === undefined || isNarrow ? null : (
        <Row gap={0}>
          <Button variant="quiet" to={page.address}>{short(page.title, PAGE_LETTERS)}</Button>
          {others.length === 0 ? null : <Button variant="quiet" onPress={() => show('pins')}>{t(others.length === 1 ? 'pages.one' : 'pages.more').replace('{count}', String(others.length))}</Button>}
        </Row>
      )}
    </>
  )
}

export function Head({ data, frame, act, onHere, onNewKey, station }: Props) {
  const t = useT()
  const visit = useVisit()
  const isNarrow = useNarrow()
  const { room, thread, files } = data
  const inThread = isNarrow && thread !== null && files === null
  const name = calledOf(room, frame.name, t)
  const inFolder = files !== null && files.folder !== null
  const follow = () => {
    if (thread) void act.run(post(`/c/${room.id}/follow`), { event: thread.root, on: !thread.following }, t(thread.following ? 'thread.unfollowed' : 'thread.followed'))
  }
  const back = () => {
    if (inThread || inFolder) void visit('get', pathOf(room.id, { at: data.at, list: data.list, panel: inFolder ? 'files' : null }), undefined, { background: true })
    else act.go(data.list ? '/activity' : isChannel(room) ? '/teams' : '/')
  }
  const faces = facesOf(data, frame).map((face, at) => <Avatar key={at} name={face} square={isChannel(room)} />)
  const state = stateOf(data, frame, t)
  const tools = <Tools data={data} frame={frame} act={act} onHere={onHere} />
  const lock = room.encrypted ? <Lock data={data} frame={frame} act={act} station={station} onNewKey={onNewKey} /> : null
  const list = data.list ? 'nav.activity' : isChannel(room) ? 'nav.teams' : 'nav.chat'
  return (
    <AppHeader title={inThread ? `${t('thread.title')} · ${name}` : name} tabs={isNarrow ? undefined : 'beside'} back={inThread || inFolder ? name : t(list)} onBack={back}>
      {inThread ? <IconButton icon="bell" label={t(thread.following ? 'thread.unfollow' : 'thread.follow')} onPress={follow} /> : null}
      {isNarrow ? inThread || room.encrypted || hereIn(data) > 0 ? null : <Row gap={0}>{faces}</Row> : faces}
      {inThread || room.encrypted ? null : <Views data={data} />}
      {isNarrow && !inThread && lock ? <Row gap={0}>{lock}<Text tone="muted" size="small">{t('lock.label')}</Text></Row> : null}
      {inThread ? null : <Spacer />}
      {isNarrow || state === '' ? null : <Text tone="muted" size="small">{state}</Text>}
      {inThread || (isNarrow && room.encrypted) ? null : <Row gap={1}>{lock}<Calling data={data} frame={frame} act={act} />{isNarrow ? null : tools}</Row>}
      {isNarrow ? tools : null}
    </AppHeader>
  )
}
