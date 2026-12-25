import { Avatar, Button, Callout, Dialog, Empty, List, ListItem, Row, Section, Stack, Text, useEffect, useShared, useState, useT } from '@a-cloud/ui'
import { post, type InCall as Data, type Join as JoinData, type SeatView } from '../generated.ts'
import type { Running } from '../CallWindow.tsx'
import { useAct } from '../shared/act.ts'
import { spanOf } from '../shared/clock.ts'
import { Frame } from '../shared/Frame.tsx'
import { areaOf } from '../shared/rail.ts'
import { pathOf, titleOf } from '../shared/rooms.ts'

export function useClock(from: string | undefined): string {
  const [now, setNow] = useState(Date.now())
  useEffect(() => {
    if (from === undefined) return
    const timer = setInterval(() => setNow(Date.now()), 1000)
    return () => clearInterval(timer)
  }, [from])
  return from === undefined ? '' : spanOf(Math.max(0, (now - Date.parse(from)) / 1000))
}

type SeatsProps = { seats: SeatView[]; me: string; leads: boolean; sound: boolean; onAction: (seat: SeatView, id: string) => void }

function Seats({ seats, me, leads, sound, onAction }: SeatsProps) {
  const t = useT()
  const actionsOf = (seat: SeatView) => {
    if (!leads || !seat.here || seat.person === me) return undefined
    const dismiss = { id: 'dismiss', icon: 'close', label: t('call.dismiss') } as const
    return sound ? [{ id: 'hush', icon: 'offline', label: t('call.hush') } as const, dismiss] : [dismiss]
  }
  const stateOf = (seat: SeatView) => t(seat.here ? 'call.here' : seat.state === 'rung' ? 'call.ringing' : seat.state === 'declined' ? 'call.declined' : 'call.gone')
  return (
    <Section title={t('panel.members')}>
      <List label={t('panel.members')} empty={t('call.nobody')}>
        {seats.map((seat) => <ListItem key={seat.person} title={seat.person === me ? `${seat.name} (${t('you')})` : seat.name} leading={[{ kind: 'avatar', name: seat.name }]} trailing={[{ kind: 'chip', label: stateOf(seat), signal: seat.here ? 'green' : 'gray' }]} actions={actionsOf(seat)} onAction={(id) => onAction(seat, id)} />)}
      </List>
    </Section>
  )
}

export function InCall({ frame, room, video, code, call, leads, sound }: Data) {
  const t = useT()
  const act = useAct()
  const seats = call?.seats ?? []
  const isIn = seats.some((seat) => seat.person === frame.me && seat.here)
  const here = seats.filter((seat) => seat.here)
  const clock = useClock(isIn ? call?.started_at : undefined)
  const title = titleOf(room, t('room.nameless'))
  const at = `/call/${room.id}` as const
  const [, setRunning] = useShared<Running | null>('call', null)
  const [ending, setEnding] = useState(false)
  const since = call?.started_at
  useEffect(() => {
    if (isIn && since !== undefined) setRunning({ room: room.id, title, since })
    else setRunning((before) => (before?.room === room.id ? null : before))
  }, [isIn, since, room.id, title])
  const enter = (audio: boolean) => void act.run(post(`${at}/enter`), { audio })
  const leave = async () => {
    if (await act.run(post(`${at}/leave`))) act.go(pathOf(room.id))
  }
  const end = async () => {
    setEnding(false)
    if (await act.run(post(`${at}/end`))) act.go(pathOf(room.id))
  }
  const choose = (seat: SeatView, id: string) => void act.run(id === 'hush' ? post(`${at}/hush`) : post(`${at}/dismiss`), { person: seat.person })
  return (
    <Frame title={title} frame={frame} at={room.kind === 'meeting' ? 'meetings' : areaOf(room)} act={act} writing actions={<Button onPress={() => act.go(pathOf(room.id))}>{t('meeting.chat')}</Button>}>
      <Callout tone="info" title={t('call.soon')}><Text>{t('call.soonAbout')}</Text></Callout>
      <Stack gap={3}>
        <Row gap={2} wrap><Avatar name={frame.name} /><Text size="large">{isIn ? `${t('call.in')} · ${clock}` : here.length > 0 ? t('call.others').replace('{count}', String(here.length)) : t('call.ready')}</Text></Row>
        <Row gap={2} wrap>
          {isIn ? <Button variant="danger" onPress={() => void leave()}>{t('call.leave')}</Button> : <Button variant="filled" onPress={() => enter(!video)}>{t(video ? 'call.enterVideo' : 'call.enterAudio')}</Button>}
          {isIn && leads && sound && here.length > 1 ? <Button onPress={() => void act.run(post(`${at}/hush`), { person: null })}>{t('call.hushAll')}</Button> : null}
          {isIn && leads && here.length > 1 ? <Button onPress={() => setEnding(true)}>{t('call.end')}</Button> : null}
          {isIn ? null : <Button onPress={() => enter(video)}>{t(video ? 'call.enterAudio' : 'call.enterVideo')}</Button>}
        </Row>
        {code === null ? null : <Text tone="muted">{`${t('meeting.code')}: ${code}`}</Text>}
      </Stack>
      <Seats seats={seats} me={frame.me} leads={leads && isIn} sound={sound} onAction={choose} />
      <Dialog title={t('call.ended')} open={ending} onClose={() => setEnding(false)}>
        <Row gap={2}>
          <Button onPress={() => setEnding(false)}>{t('cancel')}</Button>
          <Button variant="danger" onPress={() => void end()}>{t('call.end')}</Button>
        </Row>
      </Dialog>
    </Frame>
  )
}

export function Join({ frame, title, problem }: JoinData) {
  const t = useT()
  const act = useAct()
  return (
    <Frame title={title || t('meeting.join')} frame={frame} at="meetings" act={act} writing>
      <Empty icon={problem ? 'calendar' : 'people'} title={problem ? t('problem.meetingCode') : t('join.waiting').replace('{title}', title)} body={problem ? undefined : t('join.about')}>
        <Button onPress={() => act.go('/meetings')}>{t(frame.calendar ? 'nav.meetings' : 'nav.meet')}</Button>
      </Empty>
    </Frame>
  )
}
