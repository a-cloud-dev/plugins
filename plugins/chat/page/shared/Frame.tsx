import { AppHeader, CommandPicker, Hotkey, NavAction, NavItem, NavSection, Notice, Page, Toast, useEffect, useNarrow, useState, useT } from '@a-cloud/ui'
import { FolderDialog, folderOf } from '../dialogs/FolderDialog.tsx'
import { NewChannel } from '../dialogs/NewChannel.tsx'
import { NewMeeting } from '../dialogs/NewMeeting.tsx'
import { NewPoll } from '../dialogs/NewPoll.tsx'
import { NewTeam } from '../dialogs/NewTeam.tsx'
import { NewShelf, ShelfDialog } from '../dialogs/ShelfDialog.tsx'
import { Shortcuts } from '../dialogs/Shortcuts.tsx'
import { StatusDialog } from '../dialogs/StatusDialog.tsx'
import { post, type Frame as FrameData, type RoomLine } from '../generated.ts'
import type { Act } from './act.ts'
import { Column } from './Column.tsx'
import { pathFound, searchPath, toldSearch, type Finding } from './finding.ts'
import { toldGroups } from './keyList.ts'
import { pageKeys, useDoes, type Does, type Opened } from './keys.ts'
import { isChannel, newest, pathOf, titleOf } from './rooms.ts'

type Place = 'activity' | 'chat' | 'teams' | 'meetings' | 'calls'
export type Pressed = { does: string; value?: string; count: number } | null
export type Round = { label: string; icon: 'calendar' | 'edit' | 'phone'; onPress: () => void }

type Props = { title: string; tabTitle?: string; frame: FrameData; at: Place; act: Act; room?: string; team?: number; pressed?: Pressed; tools?: Parameters<typeof AppHeader>[0]['children']; actions?: Parameters<typeof AppHeader>[0]['actions']; find?: Finding; writing?: boolean; unsaved?: boolean; listed?: boolean; bare?: boolean; list?: Omit<Parameters<typeof Column>[0], 'does'>; filled?: boolean; main?: Round; children?: Parameters<typeof Page>[0]['children'] }

const counted = (label: string, count: number): string => (count > 0 ? `${label} (${count > 99 ? '99+' : count})` : label)

const numbered = (count: number): number | undefined => (count > 0 ? count : undefined)

function Keys({ does, pressed, isRoom, calendar }: { isRoom: boolean; calendar: boolean; does: Does; pressed: Pressed }) {
  const t = useT()
  useEffect(() => {
    if (pressed) does[pressed.does]?.(pressed.value)
  }, [pressed?.count])
  const own = isRoom ? [] : pageKeys(calendar)
  return (
    <>
      {toldGroups.flatMap(([group, all]) => all.map(([keys, label]) => <Hotkey key={`${group} ${keys}`} keys={keys} label={t(label)} group={t(group)} />))}
      {own.filter(([keys]) => keys !== '?').map(([keys, name, label]) => <Hotkey key={keys} keys={keys} label={t(label)} group={t('keys.lists')} onPress={() => does[name]?.()} />)}
    </>
  )
}

const BEAT_MS = 60_000

function Here({ act }: { act: Act }) {
  useEffect(() => {
    const beat = (active: boolean) => void act.ask(post('/here'), { active })
    beat(true)
    const timer = setInterval(() => beat(false), BEAT_MS)
    return () => clearInterval(timer)
  }, [])
  return null
}

function Areas({ frame, at, act }: { frame: FrameData; at: Place; act: Act }) {
  const t = useT()
  const unread = (inTeams: boolean) => frame.rooms.filter((room) => isChannel(room) === inTeams && !room.hidden && (room.unread > 0 || room.invited)).length
  return (
    <NavSection>
      <NavItem label={t('nav.activity')} icon="bell" to="/activity" onPress={() => act.go('/activity')} count={numbered(frame.news)} strong={frame.news > 0} active={at === 'activity'} />
      <NavItem label={t('nav.chat')} icon="comment" to="/" onPress={() => act.go('/')} count={numbered(unread(false))} strong={unread(false) > 0} active={at === 'chat'} />
      <NavItem label={t('nav.teams')} icon="people" to="/teams" onPress={() => act.go('/teams')} count={numbered(unread(true))} strong={unread(true) > 0} active={at === 'teams'} />
      <NavItem label={t(frame.calendar ? 'nav.meetings' : 'nav.meet')} icon={frame.calendar ? 'calendar' : 'clock'} to="/meetings" onPress={() => act.go('/meetings')} active={at === 'meetings'} />
      <NavItem label={t('nav.calls')} icon="phone" to="/calls" onPress={() => act.go('/calls')} active={at === 'calls'} />
    </NavSection>
  )
}

function Ringing({ frame, does }: { frame: FrameData; does: Does }) {
  const t = useT()
  const { ringing } = frame
  if (ringing === null) return null
  return (
    <Notice
      title={t('call.rings').replace('{name}', ringing.name)}
      text={ringing.title === ringing.name ? undefined : ringing.title}
      avatar={{ name: ringing.name }}
      actions={[
        { id: 'accept', label: t('call.accept'), icon: 'phone', tone: 'primary' },
        { id: 'decline', label: t('call.decline'), tone: 'danger' },
      ]}
      onAction={(id) => does[id]?.()}
    />
  )
}

export function Jump({ rooms, open, title, onChoose, onClose }: { rooms: RoomLine[]; open: boolean; title: string; onChoose: (room: string) => void; onClose: () => void }) {
  const t = useT()
  const options = rooms.slice(0, 500).map((room) => ({ id: room.id, label: counted(titleOf(room, t('room.nameless')), room.unread) }))
  return <CommandPicker label={title} open={open} placeholder={title} empty={t('jump.empty')} options={options} onChoose={onChoose} onClose={onClose} />
}

const holdsWords = (opened: Opened): boolean => opened !== null && opened !== 'jump' && opened !== 'keys'

type OpenedProps = { opened: Opened; frame: FrameData; act: Act; team?: number; room?: string; onClose: () => void }

function Dialogs({ opened, frame, act, team, room, onClose }: OpenedProps) {
  const t = useT()
  const isMade = typeof opened === 'object' && opened !== null
  const shelf = isMade && 'shelf' in opened ? frame.shelves.find((one) => one.id === opened.shelf) : undefined
  if (shelf) return <ShelfDialog shelf={shelf} rooms={frame.rooms.filter((one) => !isChannel(one))} act={act} onClose={onClose} />
  if (isMade && 'sorted' in opened) return <NewShelf room={opened.sorted} act={act} onClose={onClose} />
  if (isMade && 'poll' in opened) return <NewPoll room={opened.poll} act={act} onClose={onClose} />
  if (isMade && 'folder' in opened) return room === undefined ? null : <FolderDialog room={room} folder={folderOf(opened.folder)} act={act} onClose={onClose} />
  if (isMade) return 'team' in opened ? <NewChannel teams={frame.teams} team={opened.team} act={act} onClose={onClose} /> : null
  switch (opened) {
    case 'jump':
      return <Jump rooms={newest(frame)} open title={t('keys.jump')} onChoose={(id) => act.go(pathOf(id))} onClose={onClose} />
    case 'channel':
      return <NewChannel teams={frame.teams} team={team} act={act} onClose={onClose} />
    case 'team':
      return <NewTeam act={act} onClose={onClose} />
    case 'meeting':
      return <NewMeeting act={act} onClose={onClose} />
    case 'status':
      return <StatusDialog status={frame.status} act={act} onClose={onClose} />
    case 'keys':
      return <Shortcuts calendar={frame.calendar} onClose={onClose} />
    case 'shelf':
      return <NewShelf act={act} onClose={onClose} />
    default:
      return null
  }
}

export function Frame({ title, tabTitle, frame, at, act, room, team, tools, actions, find, writing = false, unsaved = false, listed = false, bare = false, list, filled = false, main, pressed = null, children }: Props) {
  const t = useT()
  const [opened, open] = useState<Opened>(null)
  const does = useDoes(frame, room, act, open, t('unreads.allRead'))
  const unread = frame.rooms.filter((one) => one.unread > 0 && !one.hidden).length
  const named = tabTitle ?? title
  const isNarrow = useNarrow()
  const round: Round = main ?? { label: t('message.new'), icon: 'edit', onPress: () => act.go('/people') }
  const isFitting = !writing && (main !== undefined || (bare && at === 'chat'))
  const search = find?.onSearch ?? ((text: string) => (text === '' ? undefined : act.go(searchPath(text))))
  const choose = (id: string) => {
    const path = pathFound(id)
    if (path === null) does[id]?.()
    else act.go(path)
  }
  return (
    <Page title={title} unsaved={unsaved || holdsWords(opened)} tabTitle={unread > 0 ? `(${unread}) ${named}` : named} fill={bare || filled} nav="strip" search={toldSearch(frame, t, find)} onSearch={search} onSearchChange={find?.onType} onCommand={choose}>
      {list || listed ? <Column frame={frame} act={act} area={at === 'teams' ? 'teams' : 'chat'} {...list} does={does} /> : null}
      {bare ? null : <AppHeader title={title} actions={actions}>{tools}</AppHeader>}
      {isNarrow && !isFitting ? null : <NavAction label={round.label} icon={round.icon} onPress={round.onPress} />}
      <Areas frame={frame} at={at} act={act} />
      <Ringing frame={frame} does={does} />
      {bare || listed ? null : <Here act={act} />}
      {children}
      {act.message === '' ? null : <Toast key={act.count} message={act.message} />}
      <Keys calendar={frame.calendar} does={does} pressed={pressed} isRoom={room !== undefined} />
      <Dialogs opened={opened} frame={frame} act={act} team={team} room={room} onClose={() => open(null)} />
    </Page>
  )
}
