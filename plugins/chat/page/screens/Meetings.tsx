import { Button, Dialog, Empty, Form, IconButton, Row, Select, Stack, Text, TextField, useNarrow, useRemember, useState, useT } from '@a-cloud/ui'
import { NewMeeting } from '../dialogs/NewMeeting.tsx'
import type { Drawn } from '../shared/meeting.ts'
import { post, type MeetingLine, type Meetings as Data } from '../generated.ts'
import { Agenda, isSoon, nearest, Next } from '../meetings/Agenda.tsx'
import { stepped, VIEWS, Week, type Shown } from '../meetings/Week.tsx'
import { newKey, useAct, type Act, type Outcome } from '../shared/act.ts'
import { dayKey, isoAt, monthOf, startOfDay } from '../shared/clock.ts'
import { Frame } from '../shared/Frame.tsx'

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
        <TextField label={t('meeting.code')} value={typed} onChange={setTyped} error={problem === '' ? undefined : problem} required />
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button type="submit" variant="filled" disabled={codeOf(typed) === ''}>{t('call.join')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}

type BarProps = { shown: Shown; day: string; onShow: (shown: Shown) => void; onDay: (day: string) => void }

function Views({ shown, onShow }: Pick<BarProps, 'shown' | 'onShow'>) {
  const t = useT()
  return <Select compact label={t('week.view')} value={shown} options={VIEWS.map((value) => ({ value, label: t(`week.${value}`) }))} onChange={(next) => onShow(VIEWS.find((one) => one === next) ?? 'work')} />
}

function Today({ onDay }: Pick<BarProps, 'onDay'>) {
  const t = useT()
  return <Button onPress={() => onDay(dayKey(Date.now()))}>{t('week.today')}</Button>
}

function Steps({ shown, day, onDay }: Omit<BarProps, 'onShow'>) {
  const t = useT()
  return (
    <>
      <IconButton icon="arrow-left" label={t('week.back')} onPress={() => onDay(stepped(day, shown, -1))} />
      <IconButton icon="arrow-right" label={t('week.on')} onPress={() => onDay(stepped(day, shown, 1))} />
    </>
  )
}

function useMeetNow(act: Act, name: string) {
  const t = useT()
  const [key] = useState(newKey)
  return async () => {
    const { ok, value, reason } = await act.ask<Outcome>(post('/meetings/now'), { title: t('meeting.of').replace('{name}', name), key })
    if (!ok) act.say(reason)
    else if (value?.go) act.go(value.go)
  }
}

function NoDates({ frame }: Pick<Data, 'frame'>) {
  const t = useT()
  const act = useAct()
  const [joining, setJoining] = useState(false)
  const now = useMeetNow(act, frame.name)
  return (
    <Frame title={t(frame.calendar ? 'nav.meetings' : 'nav.meet')} frame={frame} at="meetings" act={act} main={{ label: t('meeting.meetNow'), icon: 'calendar', onPress: () => void now() }}>
      <Empty icon="calendar" title={t(frame.calendar ? 'meetings.noCalendar' : 'meetings.nowTitle')} body={t(frame.calendar ? 'meetings.noCalendarAbout' : 'meetings.nowAbout')}>
        <Button variant="filled" onPress={() => void now()}>{t('meeting.meetNow')}</Button>
        <Button onPress={() => setJoining(true)}>{t('meeting.join')}</Button>
      </Empty>
      {joining ? <Joining act={act} onClose={() => setJoining(false)} /> : null}
    </Frame>
  )
}

export function Meetings(data: Data) {
  return data.meetings === null ? <NoDates {...data} /> : <Dates {...data} meetings={data.meetings} />
}

function Dates({ frame, meetings, live, from }: Data & { meetings: MeetingLine[] }) {
  const t = useT()
  const act = useAct()
  const [opened, open] = useState<'plan' | 'join' | null>(null)
  const [drawn, setDrawn] = useState<Drawn | undefined>(undefined)
  const [remembered, show] = useRemember<string>('', 'meetings')
  const now = useMeetNow(act, frame.name)
  const isNarrow = useNarrow()
  const shown = VIEWS.find((one) => one === remembered) ?? (isNarrow ? 'day' : 'work')
  const day = dayKey(Date.parse(from))
  const isToday = day === dayKey(Date.now())
  const isLive = (room: string | null) => room !== null && live.includes(room)
  const plan = (span?: Drawn) => {
    setDrawn(span)
    open('plan')
  }
  const goTo = (next: string) => act.go(`/meetings?from=${isoAt(next, 12, 0)}`)
  const since = isToday ? Date.now() : startOfDay(Date.parse(from))
  const coming = meetings.filter((meeting) => Date.parse(meeting.end) > since)
  const next = isToday ? nearest(coming) : undefined
  const isNear = next !== undefined && (isLive(next.room) || isSoon(next))
  const month = shown === 'list' ? null : <Text size={isNarrow ? undefined : 'large'}>{monthOf(from, t('locale'))}</Text>
  const steps = <Steps shown={shown} day={day} onDay={goTo} />
  const views = <Views shown={shown} onShow={show} />
  const tools = isNarrow ? (
    <>
      <Row gap={2}>{steps}{month}{views}</Row>
      <Today onDay={goTo} />
    </>
  ) : (
    <><Today onDay={goTo} />{steps}{month}{views}</>
  )
  const actions = (
    <>
      {isNear ? <Button variant="filled" onPress={() => act.go(`/call/${next.room}`)}>{t('call.join')}</Button> : null}
      {isNarrow ? null : <Button variant={isNear ? undefined : 'filled'} onPress={() => plan()}>{t('meeting.new')}</Button>}
      <Button onPress={() => void now()}>{t('meeting.meetNow')}</Button>
      <Button onPress={() => open('join')}>{t('meeting.join')}</Button>
    </>
  )
  const agenda = <Agenda meetings={coming} live={live} />
  return (
    <Frame title={t('nav.meetings')} frame={frame} at="meetings" act={act} tools={tools} actions={actions} main={{ label: t('meeting.new'), icon: 'calendar', onPress: () => plan() }} filled={shown !== 'list'} unsaved={opened === 'plan'}>
      {shown !== 'list' ? <Week shown={shown} day={day} meetings={meetings} isLive={isLive} act={act} onDay={goTo} onDrawn={plan} /> : null}
      {shown === 'list' && coming.length === 0 ? <Empty icon="calendar" title={t('meetings.empty')} body={t('meetings.about')} /> : null}
      {shown !== 'list' ? null : next === undefined ? agenda : (
        <Stack gap={6} columns={2}>
          <Next meeting={next} isLive={isLive(next.room)} act={act} />
          {agenda}
        </Stack>
      )}
      {opened === 'plan' ? <NewMeeting act={act} drawn={drawn} onClose={() => open(null)} /> : null}
      {opened === 'join' ? <Joining act={act} onClose={() => open(null)} /> : null}
    </Frame>
  )
}
