import { Avatar, Button, Empty, Icon, IconButton, Row, Section, Stack, Text, ToggleChip, useState, useT } from '@a-cloud/ui'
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

const nameOf = (call: CallLine, t: (key: string) => string): string => call.title || t('room.nameless')

function Again({ call, act }: { call: CallLine; act: Act }) {
  const t = useT()
  return (
    <Row gap={1}>
      <Button onPress={() => void startCall(act, call.room, false)}>{t('calls.short.video')}</Button>
      <Button onPress={() => void startCall(act, call.room, true)}>{t('calls.short.audio')}</Button>
      <IconButton icon="comment" label={t('meeting.chat')} onPress={() => act.go(pathOf(call.room))} />
    </Row>
  )
}

const Face = ({ call }: { call: CallLine }) => {
  const t = useT()
  return call.direct ? <Avatar name={call.title} /> : <Icon icon="people" label={t('kind.group')} framed />
}

function Item({ call, act }: { call: CallLine; act: Act }) {
  const t = useT()
  const isMissed = call.way === 'missed'
  const about = [t(`calls.way.${call.way}`), t(call.video ? 'calls.video' : 'calls.audio'), call.seconds > 0 && !isMissed ? spanOf(call.seconds) : ''].filter(Boolean).join(' · ')
  return (
    <Row gap={3} align="between">
      <Row gap={3}>
        <Face call={call} />
        <Stack gap={0}>
          <Text>{nameOf(call, t)}</Text>
          <Text size="small" tone={isMissed ? 'danger' : 'muted'}>{call.live ? t('call.running') : about}</Text>
        </Stack>
      </Row>
      <Row gap={3}>
        <Text size="small" tone="muted">{whenOf(call.started_at, t('locale'))}</Text>
        {call.live ? <Button variant="filled" onPress={() => void startCall(act, call.room, !call.video)}>{t('call.join')}</Button> : <Button onPress={() => void startCall(act, call.room, !call.video)}>{t('calls.back')}</Button>}
      </Row>
    </Row>
  )
}

function Card({ call, act }: { call: CallLine; act: Act }) {
  const t = useT()
  return (
    <Row gap={3} align="between">
      <Row gap={3}><Face call={call} /><Text>{nameOf(call, t)}</Text></Row>
      <Again call={call} act={act} />
    </Row>
  )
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
      {people.length === 0 ? null : <Row gap={2}>
        <Button variant="filled" disabled={busy} onPress={() => void call(false)}>{t('call.video')}</Button>
        <Button disabled={busy} onPress={() => void call(true)}>{t('call.audio')}</Button>
      </Row>}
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
      <Stack gap={6} columns={2}>
        <Stack gap={4}>
          <Dialling act={act} />
          <Section title={t('calls.often')}>
            <Stack gap={3}>{often.map((call) => <Card key={call.room} call={call} act={act} />)}</Stack>
          </Section>
        </Stack>
        <Section title={t('calls.history')}>
          <Stack gap={3}>
            <Row gap={1} wrap>{WAYS.map((one) => <ToggleChip key={one} label={t(`calls.only.${one}`)} pressed={way === one} onChange={(on) => setWay(on ? one : '')} />)}</Row>
            {shown.length === 0 ? <Text tone="muted">{t('calls.nothing')}</Text> : shown.map((call) => <Item key={call.id} call={call} act={act} />)}
          </Stack>
        </Section>
      </Stack>
    </Frame>
  )
}
