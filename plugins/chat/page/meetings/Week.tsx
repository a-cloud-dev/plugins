import { Button, Calendar, Menu, Row, Stack, Tag, Text, useState, useT } from '@a-cloud/ui'
import { ChangeMeeting } from '../dialogs/ChangeMeeting.tsx'
import { CancelMeeting, type Ending } from '../dialogs/CancelMeeting.tsx'
import { drawnOf, type Drawn } from '../shared/meeting.ts'
import type { MeetingLine } from '../generated.ts'
import type { Act } from '../shared/act.ts'
import { dayKey, dayOf } from '../shared/clock.ts'
import { pathOf } from '../shared/rooms.ts'
import { namedIn, spanned } from './Agenda.tsx'

export const VIEWS = ['work', 'week', 'day', 'list'] as const
export type Shown = (typeof VIEWS)[number]

const WEEKEND = [6, 7]
const WORK = { from: 480, to: 1080, weekdays: [1, 2, 3, 4, 5] }
const MOST_ID = 200

export function stepped(day: string, shown: Shown, step: number): string {
  const [year = 0, month = 1, date = 1] = day.split('-').map(Number)
  return dayKey(new Date(year, month - 1, date + step * (shown === 'day' ? 1 : 7), 12).getTime())
}

export const idOf = (meeting: MeetingLine): string => `${meeting.start} ${meeting.uid}`.slice(0, MOST_ID)

export function entryOf(meeting: MeetingLine, isLive: boolean, title: string) {
  const [start, end] = meeting.all_day ? [meeting.start.slice(0, 10), meeting.end.slice(0, 10)] : [meeting.start, meeting.end]
  return {
    id: idOf(meeting),
    title,
    start,
    end: end < start ? start : end,
    allDay: meeting.all_day,
    signal: isLive ? ('green' as const) : meeting.room === null ? ('gray' as const) : ('indigo' as const),
    editable: false,
    ...(meeting.room === null && meeting.place === '' ? {} : { detail: meeting.room === null ? meeting.place : meeting.people.join(', ').slice(0, 300) }),
  }
}

function Card({ meeting, isLive, act, onAsk }: { meeting: MeetingLine; isLive: boolean; act: Act; onAsk: (what: 'change' | 'cancel') => void }) {
  const t = useT()
  const { room, code } = meeting
  const more = [
    ...(code === null ? [] : [{ id: 'link', label: t('meeting.link'), icon: 'link' as const, copy: `/join/${code}` }]),
    ...(meeting.mine ? [{ id: 'change', label: t('meeting.change'), icon: 'edit' as const }, { id: 'cancel', label: t('meeting.cancel'), icon: 'trash' as const, danger: true }] : []),
  ]
  return (
    <Stack gap={3}>
      <Stack gap={1}>
        <Text size="large">{namedIn(meeting, t)}</Text>
        <Text tone="muted">{`${dayOf(meeting.start, t('locale'))}, ${spanned(meeting, t)}`}</Text>
        {meeting.place === '' ? null : <Text tone="muted">{meeting.place}</Text>}
        {isLive ? <Row><Tag label={t('call.running')} signal="green" strong /></Row> : null}
      </Stack>
      {meeting.people.length === 0 ? null : <Text>{meeting.people.join(', ')}</Text>}
      {room === null ? null : (
        <Row gap={2}>
          <Button variant="filled" onPress={() => act.go(`/call/${room}`)}>{t('call.join')}</Button>
          <Button onPress={() => act.go(pathOf(room))}>{t('meeting.chat')}</Button>
          {more.length === 0 ? null : <Menu label={t('meeting.more')} icon="more" items={more} onChoose={(id) => (id === 'change' || id === 'cancel' ? onAsk(id) : undefined)} />}
        </Row>
      )}
    </Stack>
  )
}

type Props = { shown: Exclude<Shown, 'list'>; day: string; meetings: MeetingLine[]; isLive: (room: string | null) => boolean; act: Act; onDay: (day: string) => void; onDrawn: (span: Drawn) => void }

export function Week({ shown, day, meetings, isLive, act, onDay, onDrawn }: Props) {
  const t = useT()
  const [chosen, choose] = useState<string | null>(null)
  const [asked, ask] = useState<(Ending & { what: 'change' | 'cancel' }) | null>(null)
  const meeting = meetings.find((one) => idOf(one) === chosen)
  return (
    <>
      <Calendar
        label={t('nav.meetings')}
        view={shown === 'day' ? 'day' : 'week'}
        date={day}
        entries={meetings.map((one) => entryOf(one, isLive(one.room), namedIn(one, t)))}
        hiddenWeekdays={shown === 'work' ? WEEKEND : undefined}
        workHours={WORK}
        onOpen={choose}
        onClose={() => choose(null)}
        onDate={onDay}
        onDay={onDay}
        onCreate={(span) => onDrawn(drawnOf(span))}
      >
        {meeting ? <Card meeting={meeting} isLive={isLive(meeting.room)} act={act} onAsk={(what) => { ask({ what, room: meeting.room ?? '', title: namedIn(meeting, t) }); choose(null) }} /> : null}
      </Calendar>
      {asked?.what === 'change' ? <ChangeMeeting room={asked.room} act={act} onClose={() => ask(null)} /> : null}
      {asked?.what === 'cancel' ? <CancelMeeting ending={asked} act={act} onClose={() => ask(null)} /> : null}
    </>
  )
}
