import { Button, Dialog, Empty, Form, List, ListItem, Row, Section, TextField, useState, useT, type Mark } from '@a-cloud/ui'
import { post, type MeetingLine, type Meetings as Data } from '../generated.ts'
import { NewMeeting } from '../dialogs/NewMeeting.tsx'
import { newKey, useAct, type Act, type Outcome } from '../shared/act.ts'
import { dayOf, sameDay, timeOf } from '../shared/clock.ts'
import { Frame } from '../shared/Frame.tsx'
import { pathOf } from '../shared/rooms.ts'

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

function Item({ meeting, isLive, act }: { meeting: MeetingLine; isLive: boolean; act: Act }) {
  const t = useT()
  const locale = t('locale')
  const { room } = meeting
  const isNow = Date.parse(meeting.start) <= Date.now() && Date.parse(meeting.end) > Date.now()
  const marks: Mark[] = isLive ? [{ kind: 'tag', label: t('call.running'), signal: 'green', strong: true }] : isNow && !meeting.all_day ? [{ kind: 'tag', label: t('meeting.now'), signal: 'blue' }] : []
  const time = meeting.all_day ? t('meeting.allDay') : `${timeOf(meeting.start, locale)} – ${timeOf(meeting.end, locale)}`
  return (
    <ListItem
      title={meeting.title || t('meeting.untitled')}
      description={[time, room === null ? meeting.place : ''].filter(Boolean).join(' · ')}
      leading={[{ kind: 'icon', icon: room === null ? 'calendar' : 'people', label: t(room === null ? 'meeting.entry' : 'meeting.one'), framed: true }]}
      trailing={marks}
      to={room === null ? undefined : pathOf(room)}
      actions={room === null ? undefined : [{ id: 'join', icon: 'open', label: t('call.join') }, { id: 'chat', icon: 'comment', label: t('meeting.chat') }]}
      onAction={(id) => act.go(id === 'join' ? `/call/${room}` : pathOf(room ?? ''))}
    />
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
      {days(meetings).map((day) => {
        const title = dayOf(day[0]?.start ?? '', t('locale'))
        return (
          <Section key={title} title={title}>
            <List label={title}>{day.map((meeting) => <Item key={`${meeting.uid} ${meeting.start}`} meeting={meeting} isLive={meeting.room !== null && live.includes(meeting.room)} act={act} />)}</List>
          </Section>
        )
      })}
      {opened === 'plan' ? <NewMeeting act={act} onClose={() => open(null)} /> : null}
      {opened === 'join' ? <Joining act={act} onClose={() => open(null)} /> : null}
    </Frame>
  )
}
