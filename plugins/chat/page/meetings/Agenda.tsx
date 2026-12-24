import { Button, List, ListItem, Menu, Row, Section, Stack, Tag, Text, useState, useT, type Mark } from '@a-cloud/ui'
import { ChangeMeeting } from '../dialogs/ChangeMeeting.tsx'
import { CancelMeeting } from '../dialogs/CancelMeeting.tsx'
import type { MeetingLine } from '../generated.ts'
import type { Act } from '../shared/act.ts'
import { dayOf, sameDay, timeOf } from '../shared/clock.ts'
import { pathOf } from '../shared/rooms.ts'

const NEAR_MS = 15 * 60_000
const FACES = 3

const days = (meetings: MeetingLine[]): MeetingLine[][] =>
  meetings.reduce<MeetingLine[][]>((all, meeting) => {
    const last = all.at(-1)
    if (last?.[0] && sameDay(last[0].start, meeting.start)) last.push(meeting)
    else all.push([meeting])
    return all
  }, [])

export const isSoon = (meeting: MeetingLine, now = Date.now()): boolean => Date.parse(meeting.start) - now < NEAR_MS && Date.parse(meeting.end) > now

export const namedIn = (meeting: MeetingLine, t: (key: string) => string): string => meeting.title || t(meeting.busy ? 'meeting.busy' : 'meeting.untitled')

export const nearest = (meetings: MeetingLine[], now = Date.now()): MeetingLine | undefined =>
  meetings.find((meeting) => meeting.room !== null && !meeting.all_day && Date.parse(meeting.end) > now)

export const spanned = (meeting: MeetingLine, t: (key: string) => string): string =>
  meeting.all_day ? t('meeting.allDay') : `${timeOf(meeting.start, t('locale'))} – ${timeOf(meeting.end, t('locale'))}`

export type ItemProps = { meeting: MeetingLine; isLive: boolean; act: Act }

export function Next({ meeting, isLive, act }: ItemProps) {
  const t = useT()
  const isNear = isLive || isSoon(meeting)
  const [asked, ask] = useState<'change' | 'cancel' | null>(null)
  const room = meeting.room ?? ''
  const more = [
    ...(meeting.code === null ? [] : [{ id: 'link', label: t('meeting.link'), icon: 'link' as const, copy: `/join/${meeting.code}` }]),
    { id: 'chat', label: t('meeting.chat'), icon: 'comment' as const },
    ...(meeting.mine ? [{ id: 'change', label: t('meeting.change'), icon: 'edit' as const }, { id: 'cancel', label: t('meeting.cancel'), icon: 'trash' as const, danger: true }] : []),
  ]
  return (
    <Section title={t('meeting.next')}>
      <Stack gap={3}>
        <Stack gap={1}>
          <Text size="large">{namedIn(meeting, t)}</Text>
          <Text tone="muted">{`${dayOf(meeting.start, t('locale'))}, ${spanned(meeting, t)}`}</Text>
          {isLive ? <Row><Tag label={t('call.running')} signal="green" strong /></Row> : null}
        </Stack>
        <Row gap={2}>
          <Button variant={isNear ? 'filled' : 'outlined'} onPress={() => act.go(`/call/${meeting.room}`)}>{t('call.join')}</Button>
          <Menu label={t('meeting.more')} icon="more" items={more} onChoose={(id) => (id === 'chat' ? act.go(pathOf(room)) : id === 'change' || id === 'cancel' ? ask(id) : undefined)} />
        </Row>
        {asked === 'change' ? <ChangeMeeting room={room} act={act} onClose={() => ask(null)} /> : null}
        {asked === 'cancel' ? <CancelMeeting ending={{ room, title: namedIn(meeting, t) }} act={act} onClose={() => ask(null)} /> : null}
        {meeting.people.length === 0 ? null : (
          <List label={t('panel.members')}>
            {meeting.people.map((name) => <ListItem key={name} title={name} leading={[{ kind: 'avatar', name }]} />)}
          </List>
        )}
      </Stack>
    </Section>
  )
}

function Item({ meeting, isLive }: Omit<ItemProps, 'act'>) {
  const t = useT()
  const { room, people } = meeting
  const isNow = Date.parse(meeting.start) <= Date.now() && Date.parse(meeting.end) > Date.now()
  const faces: Mark[] = people.slice(0, FACES).map((name) => ({ kind: 'avatar', name, label: name }))
  if (people.length > FACES) faces.push({ kind: 'text', text: `+${people.length - FACES}`, tone: 'muted' })
  if (isLive) faces.push({ kind: 'tag', label: t('call.running'), signal: 'green', strong: true, to: `/call/${room}` })
  else if (isNow && !meeting.all_day) faces.push({ kind: 'tag', label: t('meeting.now'), signal: 'blue' })
  return (
    <ListItem
      title={namedIn(meeting, t)}
      description={[spanned(meeting, t), room === null ? meeting.place : ''].filter(Boolean).join(' · ')}
      leading={[{ kind: 'icon', icon: room === null ? 'calendar' : 'people', label: t(room === null ? 'meeting.entry' : 'meeting.one'), framed: true }]}
      trailing={faces}
      to={room === null ? undefined : pathOf(room)}
    />
  )
}

export function Agenda({ meetings, live }: { meetings: MeetingLine[]; live: string[] }) {
  const t = useT()
  return (
    <Stack gap={4}>
      {days(meetings).map((day) => {
        const title = dayOf(day[0]?.start ?? '', t('locale'))
        return (
          <Section key={title} title={title}>
            <List label={title}>{day.map((meeting) => <Item key={`${meeting.uid} ${meeting.start}`} meeting={meeting} isLive={meeting.room !== null && live.includes(meeting.room)} />)}</List>
          </Section>
        )
      })}
    </Stack>
  )
}
