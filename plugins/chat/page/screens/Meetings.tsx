import { Button, Dialog, Empty, Form, Menu, Row, Select, Spacer, Stack, Text, TextField, useRemember, useState, useT } from '@a-cloud/ui'
import { NewMeeting, type Drawn } from '../dialogs/NewMeeting.tsx'
import { post, type Meetings as Data } from '../generated.ts'
import { Agenda, isSoon, nearest, Next } from '../meetings/Agenda.tsx'
import { stepped, VIEWS, Week, type Shown } from '../meetings/Week.tsx'
import { newKey, useAct, type Act, type Outcome } from '../shared/act.ts'
import { dayKey, isoAt, monthOf, startOfDay } from '../shared/clock.ts'
import { Frame } from '../shared/Frame.tsx'
import { isPhone } from '../shared/phone.ts'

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

type BarProps = { shown: Shown; day: string; onShow: (shown: Shown) => void; onDay: (day: string) => void }

function Views({ shown, onShow }: Pick<BarProps, 'shown' | 'onShow'>) {
  const t = useT()
  return <Select compact label={t('week.view')} value={shown} options={VIEWS.map((value) => ({ value, label: t(`week.${value}`) }))} onChange={(next) => onShow(VIEWS.find((one) => one === next) ?? 'work')} />
}

function Steps({ shown, day, onDay }: Omit<BarProps, 'onShow'>) {
  const t = useT()
  return (
    <>
      <Button onPress={() => onDay(stepped(day, shown, -1))}>{t('week.back')}</Button>
      <Button onPress={() => onDay(dayKey(Date.now()))}>{t('week.today')}</Button>
      <Button onPress={() => onDay(stepped(day, shown, 1))}>{t('week.on')}</Button>
    </>
  )
}

export function Meetings({ frame, meetings, live, from }: Data) {
  const t = useT()
  const act = useAct()
  const [opened, open] = useState<'plan' | 'join' | null>(null)
  const [drawn, setDrawn] = useState<Drawn | undefined>(undefined)
  const [remembered, show] = useRemember<string>(isPhone() ? 'day' : 'work', 'meetings')
  const [key] = useState(newKey)
  const shown = VIEWS.find((one) => one === remembered) ?? 'work'
  const day = dayKey(Date.parse(from))
  const isToday = day === dayKey(Date.now())
  const isLive = (room: string | null) => room !== null && live.includes(room)
  const now = async () => {
    const { ok, value, reason } = await act.ask<Outcome>(post('/meetings/now'), { title: t('meeting.of').replace('{name}', frame.name), key })
    if (!ok) act.say(reason)
    else if (value?.go) act.go(value.go)
  }
  const plan = (span?: Drawn) => {
    setDrawn(span)
    open('plan')
  }
  const goTo = (next: string) => act.go(`/meetings?from=${isoAt(next, 12, 0)}`)
  const since = isToday ? Date.now() : startOfDay(Date.parse(from))
  const coming = meetings.filter((meeting) => Date.parse(meeting.end) > since)
  const next = isToday ? nearest(coming) : undefined
  const isNear = next !== undefined && (isLive(next.room) || isSoon(next))
  const more = [
    ...(isNear && isPhone() ? [{ id: 'plan', label: t('meeting.new'), icon: 'calendar' as const }] : []),
    { id: 'join', label: t('meeting.join'), icon: 'link' as const },
    ...(isNear || isPhone() ? [{ id: 'now', label: t('meeting.meetNow'), icon: 'phone' as const }] : []),
    { id: 'today', label: t('week.today'), icon: 'clock' as const, separator: true },
    ...(isPhone() ? [{ id: 'on', label: t('week.on') }, { id: 'back', label: t('week.back') }] : []),
  ]
  const choose = (id: string) => {
    if (id === 'today') goTo(dayKey(Date.now()))
    else if (id === 'on' || id === 'back') goTo(stepped(day, shown, id === 'on' ? 1 : -1))
    else if (id === 'join') open('join')
    else if (id === 'now') void now()
    else plan()
  }
  const tools = (
    <>
      {isPhone() ? null : <Steps shown={shown} day={day} onDay={goTo} />}
      {isPhone() || shown === 'list' ? null : <Text size="large">{monthOf(from, t('locale'))}</Text>}
      <Views shown={shown} onShow={show} />
      <Menu label={t('meeting.more')} icon="more" items={more} onChoose={choose} />
      <Spacer />
      {isNear || isPhone() ? null : <Button onPress={() => void now()}>{t('meeting.meetNow')}</Button>}
      {isNear && isPhone() ? null : <Button variant={isNear ? undefined : 'filled'} onPress={() => plan()}>{t('meeting.new')}</Button>}
      {isNear ? <Button variant="filled" onPress={() => act.go(`/call/${next.room}`)}>{t('call.join')}</Button> : null}
    </>
  )
  const agenda = <Agenda meetings={coming} live={live} />
  return (
    <Frame title={t('nav.meetings')} frame={frame} at="meetings" act={act} tools={tools} main={{ label: t('meeting.new'), onPress: () => plan() }} filled={shown !== 'list'}>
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
