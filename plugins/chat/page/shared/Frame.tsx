import { CommandPicker, Hotkey, NavAction, NavItem, NavSection, Page, Toast, useEffect, useState, useT } from '@a-cloud/ui'
import { NewChannel } from '../dialogs/NewChannel.tsx'
import { NewShelf, ShelfDialog } from '../dialogs/ShelfDialog.tsx'
import { Shortcuts } from '../dialogs/Shortcuts.tsx'
import { StatusDialog } from '../dialogs/StatusDialog.tsx'
import type { Frame as FrameData, RoomLine } from '../generated.ts'
import type { Act } from './act.ts'
import { PAGE_KEYS, useDoes, type Opened } from './keys.ts'
import { isChannel, newest, pathOf, sections, titleOf, type Shown } from './rooms.ts'

export type Place = 'home' | 'unreads' | 'threads' | 'activity' | 'later' | 'drafts' | 'channels' | 'people' | 'search' | 'room'
export type Pressed = { does: string; count: number } | null
type Props = { title: string; tabTitle?: string; frame: FrameData; at: Place; act: Act; room?: string; pressed?: Pressed; children?: Parameters<typeof Page>[0]['children'] }

const iconOf = (room: RoomLine) => (room.encrypted ? 'lock' : room.kind === 'direct' ? 'user' : room.kind === 'group' ? 'people' : room.listed ? 'comment' : 'lock')

const counted = (label: string, count: number): string => (count > 0 ? `${label} (${count > 99 ? '99+' : count})` : label)

function RoomItem({ room, current }: { room: RoomLine; current?: string }) {
  const t = useT()
  const name = room.name.trim() || t('room.nameless')
  const label = room.invited ? `${name} · ${t('nav.invited')}` : counted(name, room.unread)
  return <NavItem label={room.draft && room.unread === 0 && room.id !== current ? `${label} ✎` : label} icon={iconOf(room)} to={pathOf(room.id)} active={room.id === current} />
}

function RoomSection({ shown, current, onAdd, onEdit }: { shown: Shown; current?: string; onAdd: (what: 'channels' | 'direct') => void; onEdit: (shelf: number) => void }) {
  const t = useT()
  const own = typeof shown.id === 'number' ? shown.id : null
  if (shown.id === 'starred' && shown.rooms.length === 0) return null
  const title = own === null ? t(`nav.${shown.id}`) : shown.title
  const action = own !== null ? t('shelf.edit') : shown.id === 'channels' ? t('channel.new') : shown.id === 'direct' ? t('message.new') : undefined
  const press = () => {
    if (own !== null) onEdit(own)
    else if (shown.id === 'channels' || shown.id === 'direct') onAdd(shown.id)
  }
  return (
    <NavSection title={title} action={action} onAction={action === undefined ? undefined : press}>
      {shown.rooms.map((room) => <RoomItem key={room.id} room={room} current={current} />)}
    </NavSection>
  )
}

function Keys({ does, pressed, isRoom }: { isRoom: boolean; does: Record<string, () => void>; pressed: Pressed }) {
  const t = useT()
  useEffect(() => {
    if (pressed) does[pressed.does]?.()
  }, [pressed?.count])
  return <>{PAGE_KEYS.filter(([keys]) => !isRoom || !/[a-z]/.test(keys)).map(([keys, name, label]) => <Hotkey key={keys} keys={keys} label={t(label)} onPress={() => does[name]?.()} />)}</>
}

function Fixed({ frame, at }: { frame: FrameData; at: Place }) {
  const t = useT()
  const unread = frame.rooms.filter((room) => room.unread > 0).length
  return (
    <NavSection>
      <NavItem label={t('nav.home')} icon="inbox" to="/" active={at === 'home'} />
      <NavItem label={counted(t('nav.unreads'), unread)} icon="list" to="/unreads" active={at === 'unreads'} />
      <NavItem label={t('nav.threads')} icon="comment" to="/threads" active={at === 'threads'} />
      <NavItem label={t('nav.activity')} icon="bell" to="/activity" active={at === 'activity'} />
      <NavItem label={counted(t('nav.later'), frame.due)} icon="bookmark" to="/later" active={at === 'later'} />
      <NavItem label={counted(t('nav.drafts'), frame.drafts)} icon="edit" to="/drafts" active={at === 'drafts'} />
      <NavItem label={t('nav.search')} icon="search" to="/search" active={at === 'search'} />
    </NavSection>
  )
}

export function Jump({ rooms, open, title, onChoose, onClose }: { rooms: RoomLine[]; open: boolean; title: string; onChoose: (room: string) => void; onClose: () => void }) {
  const t = useT()
  const options = rooms.slice(0, 500).map((room) => ({ id: room.id, label: counted(titleOf(room, t('room.nameless')), room.unread) }))
  return <CommandPicker label={title} open={open} placeholder={title} empty={t('jump.empty')} options={options} onChoose={onChoose} onClose={onClose} />
}

export function Frame({ title, tabTitle, frame, at, act, room, pressed = null, children }: Props) {
  const t = useT()
  const [opened, open] = useState<Opened>(null)
  const close = () => open(null)
  const does = useDoes(frame, room, open)
  const shelf = frame.shelves.find((one) => one.id === opened)
  const unread = frame.rooms.filter((one) => one.unread > 0).length
  const named = tabTitle ?? title
  const add = (what: 'channels' | 'direct') => (what === 'channels' ? open('channel') : act.go('/people'))
  return (
    <Page title={title} tabTitle={unread > 0 ? `(${unread}) ${named}` : named}>
      <NavAction label={t('message.new')} icon="edit" onPress={() => act.go('/people')} />
      <Fixed frame={frame} at={at} />
      {sections(frame, room).map((shown) => <RoomSection key={shown.id} shown={shown} current={room} onAdd={add} onEdit={open} />)}
      <NavSection title={t('nav.more')} action={t('shelf.new')} onAction={() => open('shelf')}>
        <NavItem label={t('nav.browse')} icon="folder" to="/channels" active={at === 'channels'} />
        <NavItem label={t('nav.people')} icon="people" to="/people" active={at === 'people'} />
      </NavSection>
      {children}
      {act.message === '' ? null : <Toast key={act.count} message={act.message} />}
      <Keys does={does} pressed={pressed} isRoom={at === 'room'} />
      <Jump rooms={newest(frame)} open={opened === 'jump'} title={t('keys.jump')} onChoose={(id) => act.go(pathOf(id))} onClose={close} />
      {opened === 'channel' ? <NewChannel act={act} onClose={close} /> : null}
      {opened === 'status' ? <StatusDialog status={frame.status} act={act} onClose={close} /> : null}
      {opened === 'keys' ? <Shortcuts onClose={close} /> : null}
      {opened === 'shelf' ? <NewShelf act={act} onClose={close} /> : null}
      {shelf ? <ShelfDialog shelf={shelf} rooms={frame.rooms.filter((one) => isChannel(one) || one.name !== '')} act={act} onClose={close} /> : null}
    </Page>
  )
}
