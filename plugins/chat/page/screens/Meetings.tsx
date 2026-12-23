import { Button, Dialog, Empty, Form, List, ListItem, Menu, Row, Section, Stack, Tag, Text, TextField, useState, useT, type Mark } from '@a-cloud/ui'
import { post, type MeetingLine, type Meetings as Data } from '../generated.ts'
import { NewMeeting } from '../dialogs/NewMeeting.tsx'
import { newKey, useAct, type Act, type Outcome } from '../shared/act.ts'
import { dayOf, sameDay, timeOf } from '../shared/clock.ts'
import { Frame } from '../shared/Frame.tsx'
import { pathOf } from '../shared/rooms.ts'

const NEAR_MS = 15 * 60_000
const FACES = 4

export const codeOf = (typed: string): string => /(?:\/join\/)?([a-z0-9-]+)\/?$/i.exec(typed.trim())?.[1]?.toLowerCase() ?? ''

function Joining({ act, onClose }: { act: Act; onClose: () => void }) {
  const t = useT()
  const [typed, setTyped] = useState('')
  const [problem, setProblem] = useState('')
  const join = async () => {
    const { ok, value, reason } = await act.ask<Outcome>(post('/join'), { code: codeOf(typed) })
    if (!ok) return setProblem(reason)
    onClose()
    if (value?.go) act.go(value.go)
    else if (value?.note) act.say(t(value.note))
  }
  return (
    <Dialog title={t('meeting.join')} description={t('meeting.joinAbout')} open onClose={onClose}>
      <Form label={t('meeting.join')} onSubmit={() => void join()}>
        <TextField label={t('meeting.code')} value={typed} onChange={setTyped} error={problem === '' ? undefined : problem} autoFocus required />
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button type="submit" variant="filled" disabled={codeOf(typed) === ''}>{t('call.join')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}

const days = (meetings: MeetingLine[]): MeetingLine[][] =>
  meetings.reduce<MeetingLine[][]>((all, meeting) => {
    const last = all.at(-1)
    if (last?.[0] && sameDay(last[0].start, meeting.start)) last.push(meeting)
    else all.push([meeting])
    return all
  }, [])

export const nearest = (meetings: MeetingLine[], now = Date.now()): MeetingLine | undefined =>
  meetings.find((meeting) => meeting.room !== null && !meeting.all_day && Date.parse(meeting.end) > now)

const spanned = (meeting: MeetingLine, t: (key: string) => string): string =>
  meeting.all_day ? t('meeting.allDay') : `${timeOf(meeting.start, t('locale'))} – ${timeOf(meeting.end, t('locale'))}`

type ItemProps = { meeting: MeetingLine; isLive: boolean; act: Act }

function Next({ meeting, isLive, act }: ItemProps) {
  const t = useT()
  const isNear = isLive || Date.parse(meeting.start) - Date.now() < NEAR_MS
  const more = [
    ...(meeting.code === null ? [] : [{ id: 'link', label: t('meeting.link'), icon: 'link' as const, copy: `/join/${meeting.code}` }]),
    { id: 'chat', label: t('meeting.chat'), icon: 'comment' as const },
  ]
  return (
    <Section title={t('meeting.next')}>
      <Stack gap={3}>
        <Stack gap={1}>
          <Text size="large">{meeting.title || t('meeting.untitled')}</Text>
          <Text tone="muted">{`${dayOf(meeting.start, t('locale'))}, ${spanned(meeting, t)}`}</Text>
          {isLive ? <Row><Tag label={t('call.running')} signal="green" strong /></Row> : null}
        </Stack>
        <Row gap={2}>
          <Button variant={isNear ? 'filled' : 'outlined'} onPress={() => act.go(`/call/${meeting.room}`)}>{t('call.join')}</Button>
          <Menu label={t('meeting.more')} icon="more" items={more} onChoose={(id) => id === 'chat' && act.go(pathOf(meeting.room ?? ''))} />
        </Row>
        {meeting.people.length === 0 ? null : (
          <List label={t('panel.members')}>
            {meeting.people.map((name) => <ListItem key={name} title={name} leading={[{ kind: 'avatar', name }]} />)}
          </List>
        )}
      </Stack>
    </Section>
  )
}

function Item({ meeting, isLive, act }: ItemProps) {
  const t = useT()
  const { room, people } = meeting
  const isNow = Date.parse(meeting.start) <= Date.now() && Date.parse(meeting.end) > Date.now()
  const faces: Mark[] = people.slice(0, FACES).map((name) => ({ kind: 'avatar', name, label: name }))
  if (people.length > FACES) faces.push({ kind: 'text', text: `+${people.length - FACES}`, tone: 'muted' })
  if (isLive) faces.push({ kind: 'tag', label: t('call.running'), signal: 'green', strong: true })
  else if (isNow && !meeting.all_day) faces.push({ kind: 'tag', label: t('meeting.now'), signal: 'blue' })
  return (
    <ListItem
      title={meeting.title || t('meeting.untitled')}
      description={[spanned(meeting, t), room === null ? meeting.place : ''].filter(Boolean).join(' · ')}
      leading={[{ kind: 'icon', icon: room === null ? 'calendar' : 'people', label: t(room === null ? 'meeting.entry' : 'meeting.one'), framed: true }]}
      trailing={faces}
      to={room === null ? undefined : pathOf(room)}
      actions={room === null ? undefined : [{ id: 'join', icon: 'open', label: t('call.join') }, { id: 'chat', icon: 'comment', label: t('meeting.chat') }]}
      onAction={(id) => act.go(id === 'join' ? `/call/${room}` : pathOf(room ?? ''))}
    />
  )
}

function Agenda({ meetings, live, act }: { meetings: MeetingLine[]; live: string[]; act: Act }) {
  const t = useT()
  return (
    <Stack gap={4}>
      {days(meetings).map((day) => {
        const title = dayOf(day[0]?.start ?? '', t('locale'))
        return (
          <Section key={title} title={title}>
            <List label={title}>{day.map((meeting) => <Item key={`${meeting.uid} ${meeting.start}`} meeting={meeting} isLive={meeting.room !== null && live.includes(meeting.room)} act={act} />)}</List>
          </Section>
        )
      })}
    </Stack>
  )
}

export function Meetings({ frame, meetings, live }: Data) {
  const t = useT()
  const act = useAct()
  const [opened, open] = useState<'plan' | 'join' | null>(null)
  const [key] = useState(newKey)
  const now = async () => {
    const { ok, value, reason } = await act.ask<Outcome>(post('/meetings/now'), { title: t('meeting.of').replace('{name}', frame.name), key })
    if (!ok) act.say(reason)
    else if (value?.go) act.go(value.go)
  }
  const next = nearest(meetings)
  const tools = (
    <>
        <Button variant="filled" onPress={() => void now()}>{t('meeting.meetNow')}</Button>
        <Button onPress={() => open('plan')}>{t('meeting.new')}</Button>
        <Button onPress={() => open('join')}>{t('meeting.join')}</Button>
    </>
  )
  return (
    <Frame title={t('nav.meetings')} frame={frame} at="meetings" act={act} tools={tools}>
      {meetings.length === 0 ? <Empty icon="calendar" title={t('meetings.empty')} body={t('meetings.about')} /> : null}
      {next === undefined ? <Agenda meetings={meetings} live={live} act={act} /> : (
        <Stack gap={6} columns={2}>
          <Next meeting={next} isLive={next.room !== null && live.includes(next.room)} act={act} />
          <Agenda meetings={meetings} live={live} act={act} />
        </Stack>
      )}
      {opened === 'plan' ? <NewMeeting act={act} onClose={() => open(null)} /> : null}
      {opened === 'join' ? <Joining act={act} onClose={() => open(null)} /> : null}
    </Frame>
  )
}
