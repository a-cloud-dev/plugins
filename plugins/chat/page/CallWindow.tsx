import { Button, DockWindow, Row, Text, useCall, useEffect, useShared, useT, useVisit } from '@a-cloud/ui'
import { post } from './generated.ts'
import { useClock } from './screens/Call.tsx'
import { pathOf } from './shared/rooms.ts'

type Staying = { here: boolean }
export type Running = { room: string; title: string; since: string }

const STAY_MS = 40_000

export function CallWindow() {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const [running, setRunning] = useShared<Running | null>('call', null)
  const clock = useClock(running?.since)
  const room = running?.room
  useEffect(() => {
    if (room === undefined) return
    const stay = async () => {
      const { data, errors } = await call('post', post(`/call/${room}/stay`))
      if (Object.keys(errors).length === 0 && !(data as Staying | undefined)?.here) setRunning(null)
    }
    const timer = setInterval(() => void stay(), STAY_MS)
    return () => clearInterval(timer)
  }, [room])
  if (running === null) return null
  const at = `/call/${running.room}` as const
  const leave = async () => {
    const { errors } = await call('post', post(`${at}/leave`))
    if (Object.keys(errors).length === 0) setRunning(null)
  }
  return (
    <DockWindow title={`${running.title} · ${clock}`} size="small" keep={{ to: at }} onClose={() => void leave()}>
      <Text>{t('call.in')}</Text>
      <Row gap={2}>
        <Button variant="filled" onPress={() => void visit('get', at)}>{t('call.back')}</Button>
        <Button onPress={() => void visit('get', pathOf(running.room))}>{t('meeting.chat')}</Button>
        <Button variant="danger" onPress={() => void leave()}>{t('call.leave')}</Button>
      </Row>
    </DockWindow>
  )
}
