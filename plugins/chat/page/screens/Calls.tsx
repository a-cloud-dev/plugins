import { Button, Empty, List, ListItem, Row, Section, Stack, ToggleChip, useState, useT, type Mark } from '@a-cloud/ui'
import { post, type CallLine, type Calls as Data } from '../generated.ts'
import { newKey, useAct, type Act, type Outcome } from '../shared/act.ts'
import { spanOf, whenOf } from '../shared/clock.ts'
import { Frame } from '../shared/Frame.tsx'
import { startCall } from '../shared/keys.ts'
import { PeoplePicker, type Chosen } from '../shared/PeoplePicker.tsx'
import { pathOf } from '../shared/rooms.ts'

const WAYS = ['in', 'out', 'missed'] as const
const MOST_OFTEN = 6

export function oftenOf(calls: CallLine[]): CallLine[] {
  const counts = new Map<string, number>()
  for (const call of calls) counts.set(call.room, (counts.get(call.room) ?? 0) + 1)
  const firsts = calls.filter((call, at) => calls.findIndex((one) => one.room === call.room) === at)
  return firsts.sort((one, other) => (counts.get(other.room) ?? 0) - (counts.get(one.room) ?? 0)).slice(0, MOST_OFTEN)
}

const actionsOf = (t: (key: string) => string) => [
  { id: 'video', icon: 'eye' as const, label: t('call.video') },
  { id: 'audio', icon: 'bell' as const, label: t('call.audio') },
  { id: 'chat', icon: 'comment' as const, label: t('meeting.chat') },
]

const does = (act: Act, room: string, id: string) => (id === 'chat' ? act.go(pathOf(room)) : void startCall(act, room, id === 'audio'))

function Item({ call, act }: { call: CallLine; act: Act }) {
  const t = useT()
  const isMissed = call.way === 'missed'
  const marks: Mark[] = call.live ? [{ kind: 'tag', label: t('call.running'), signal: 'green', strong: true }] : isMissed ? [{ kind: 'tag', label: t('calls.way.missed'), signal: 'red', strong: true }] : []
  const about = [t(`calls.way.${call.way}`), t(call.video ? 'calls.video' : 'calls.audio'), call.seconds > 0 ? spanOf(call.seconds) : ''].filter(Boolean).join(' · ')
  return <ListItem title={call.title || t('room.nameless')} description={about} meta={whenOf(call.started_at, t('locale'))} leading={[call.direct ? { kind: 'avatar', name: call.title } : { kind: 'icon', icon: 'people', label: t('kind.group'), framed: true }]} trailing={marks} to={pathOf(call.room)} actions={actionsOf(t)} onAction={(id) => does(act, call.room, id)} />
}

function Dialling({ act }: { act: Act }) {
  const t = useT()
  const [people, setPeople] = useState<Chosen[]>([])
  const [key] = useState(newKey)
  const [busy, setBusy] = useState(false)
  const call = async (audio: boolean) => {
    setBusy(true)
    const ids = people.map((person) => person.id)
    const { ok, value, reason } = await act.ask<Outcome>(post('/talk'), { people: ids, key: `${key}-${ids.join('-')}` })
    const room = value?.go?.split('/')[2]?.split('?')[0]
    if (!ok || !room) act.say(reason)
    else await startCall(act, decodeURIComponent(room), audio)
    setBusy(false)
  }
  return (
    <Stack gap={2}>
      <PeoplePicker label={t('calls.whom')} chosen={people} onChange={setPeople} act={act} />
      <Row gap={2}>
        <Button variant="filled" disabled={people.length === 0 || busy} onPress={() => void call(false)}>{t('call.video')}</Button>
        <Button disabled={people.length === 0 || busy} onPress={() => void call(true)}>{t('call.audio')}</Button>
      </Row>
    </Stack>
  )
}

export function Calls({ frame, calls }: Data) {
  const t = useT()
  const act = useAct()
  const [way, setWay] = useState('')
  const shown = calls.filter((call) => way === '' || call.way === way)
  const often = oftenOf(calls)
  if (calls.length === 0) {
    return (
      <Frame title={t('nav.calls')} frame={frame} at="calls" act={act}>
        <Dialling act={act} />
        <Empty icon="clock" title={t('calls.empty')} body={t('calls.about')} />
      </Frame>
    )
  }
  return (
    <Frame title={t('nav.calls')} frame={frame} at="calls" act={act}>
      <Dialling act={act} />
      <Section title={t('calls.often')}>
        <List label={t('calls.often')}>
          {often.map((call) => <ListItem key={call.room} title={call.title || t('room.nameless')} leading={[call.direct ? { kind: 'avatar', name: call.title } : { kind: 'icon', icon: 'people', label: t('kind.group'), framed: true }]} to={pathOf(call.room)} actions={actionsOf(t)} onAction={(id) => does(act, call.room, id)} />)}
        </List>
      </Section>
      <Section title={t('calls.history')}>
        <Row gap={1} wrap>{WAYS.map((one) => <ToggleChip key={one} label={t(`calls.only.${one}`)} pressed={way === one} onChange={(on) => setWay(on ? one : '')} />)}</Row>
        <List label={t('calls.history')} empty={t('calls.nothing')}>{shown.map((call) => <Item key={call.id} call={call} act={act} />)}</List>
      </Section>
    </Frame>
  )
}
