import { AppHeader, Avatar, Button, Callout, CommandPicker, Hotkey, IconButton, Menu, NavAction, NavItem, NavSection, Page, Row, Spacer, Text, Toast, useEffect, useState, useT } from '@a-cloud/ui'
import { NewChannel } from '../dialogs/NewChannel.tsx'
import { NewMeeting } from '../dialogs/NewMeeting.tsx'
import { NewTeam } from '../dialogs/NewTeam.tsx'
import { NewShelf, ShelfDialog } from '../dialogs/ShelfDialog.tsx'
import { Shortcuts } from '../dialogs/Shortcuts.tsx'
import { StatusDialog } from '../dialogs/StatusDialog.tsx'
import type { Frame as FrameData, RoomLine } from '../generated.ts'
import type { Act } from './act.ts'
import { PAGE_KEYS, useDoes, type Does, type Opened } from './keys.ts'
import { isChannel, newest, pathOf, titleOf } from './rooms.ts'
import { statusText } from './status.ts'

export type Place = 'activity' | 'chat' | 'teams' | 'meetings' | 'calls'
export type Pressed = { does: string; value?: string; count: number } | null
type Props = { title: string; tabTitle?: string; frame: FrameData; at: Place; act: Act; room?: string; team?: number; pressed?: Pressed; tools?: Parameters<typeof AppHeader>[0]['children']; make?: { label: string; run: () => void }; children?: Parameters<typeof Page>[0]['children'] }

const counted = (label: string, count: number): string => (count > 0 ? `${label} (${count > 99 ? '99+' : count})` : label)

function Keys({ does, pressed, isRoom }: { isRoom: boolean; does: Does; pressed: Pressed }) {
  const t = useT()
  useEffect(() => {
    if (pressed) does[pressed.does]?.(pressed.value)
  }, [pressed?.count])
  if (isRoom) return null
  return <>{PAGE_KEYS.map(([keys, name, label]) => <Hotkey key={keys} keys={keys} label={t(label)} onPress={() => does[name]?.()} />)}</>
}

function Areas({ frame, at }: { frame: FrameData; at: Place }) {
  const t = useT()
  const unread = (inTeams: boolean) => frame.rooms.filter((room) => isChannel(room) === inTeams && (room.unread > 0 || room.invited)).length
  return (
    <NavSection>
      <NavItem label={counted(t('nav.activity'), frame.news)} icon="bell" to="/activity" active={at === 'activity'} />
      <NavItem label={counted(t('nav.chat'), unread(false))} icon="comment" to="/" active={at === 'chat'} />
      <NavItem label={counted(t('nav.teams'), unread(true))} icon="people" to="/teams" active={at === 'teams'} />
      <NavItem label={t('nav.meetings')} icon="calendar" to="/meetings" active={at === 'meetings'} />
      <NavItem label={t('nav.calls')} icon="clock" to="/calls" active={at === 'calls'} />
    </NavSection>
  )
}

function Ringing({ frame, does }: { frame: FrameData; does: Does }) {
  const t = useT()
  const { ringing } = frame
  if (ringing === null) return null
  return (
    <Callout tone="info" title={t(ringing.video ? 'call.ringsVideo' : 'call.rings').replace('{name}', ringing.name)}>
      <Row gap={2} wrap>
        {ringing.title === ringing.name ? null : <Text>{ringing.title}</Text>}
        <Button variant="filled" onPress={() => does[ringing.video ? 'acceptVideo' : 'acceptAudio']?.()}>{t('call.accept')}</Button>
        <Button onPress={() => does.decline?.()}>{t('call.decline')}</Button>
      </Row>
    </Callout>
  )
}

export function Jump({ rooms, open, title, onChoose, onClose }: { rooms: RoomLine[]; open: boolean; title: string; onChoose: (room: string) => void; onClose: () => void }) {
  const t = useT()
  const options = rooms.slice(0, 500).map((room) => ({ id: room.id, label: counted(titleOf(room, t('room.nameless')), room.unread) }))
  return <CommandPicker label={title} open={open} placeholder={title} empty={t('jump.empty')} options={options} onChoose={onChoose} onClose={onClose} />
}

type OpenedProps = { opened: Opened; frame: FrameData; act: Act; team?: number; onClose: () => void }

function Dialogs({ opened, frame, act, team, onClose }: OpenedProps) {
  const t = useT()
  const isMade = typeof opened === 'object' && opened !== null
  const shelf = isMade && 'shelf' in opened ? frame.shelves.find((one) => one.id === opened.shelf) : undefined
  if (shelf) return <ShelfDialog shelf={shelf} rooms={frame.rooms.filter((one) => !isChannel(one))} act={act} onClose={onClose} />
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
      return <Shortcuts onClose={onClose} />
    case 'shelf':
      return <NewShelf act={act} onClose={onClose} />
    default:
      return null
  }
}

export function Frame({ title, tabTitle, frame, at, act, room, team, tools, make, pressed = null, children }: Props) {
  const t = useT()
  const [opened, open] = useState<Opened>(null)
  const does = useDoes(frame, room, act, open, t('unreads.allRead'))
  const unread = frame.rooms.filter((one) => one.unread > 0).length
  const named = tabTitle ?? title
  const { status } = frame
  const own = [{ id: 'status', label: t('status.set') }, { id: 'later', label: counted(t('nav.later'), frame.due) }, { id: 'shelf', label: t('shelf.new') }, { id: 'shortcuts', label: t('keys.title') }]
  return (
    <Page title={title} tabTitle={unread > 0 ? `(${unread}) ${named}` : named}>
      <AppHeader title={title}>
        {make ? <IconButton icon={at === 'chat' ? 'edit' : 'plus'} label={make.label} onPress={make.run} /> : null}
        <Spacer />
        {tools}
        <Avatar name={frame.name} />
        <Menu label={statusText(status) || t(`presence.${status.presence === '' ? 'available' : status.presence}`)} items={own} onChoose={(id) => does[id]?.()} />
      </AppHeader>
      <NavAction label={t('message.new')} icon="edit" onPress={() => act.go('/people')} />
      <Areas frame={frame} at={at} />
      <Ringing frame={frame} does={does} />
      {children}
      {act.message === '' ? null : <Toast key={act.count} message={act.message} />}
      <Keys does={does} pressed={pressed} isRoom={room !== undefined} />
      <Dialogs opened={opened} frame={frame} act={act} team={team} onClose={() => open(null)} />
    </Page>
  )
}
