import { useEffect, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import type { Act } from '../shared/act.ts'
import { changesOf, shapeOf, type Arranged, type Span } from '../shared/meeting.ts'
import { MeetingForm, type Shape } from './MeetingForm.tsx'

export function ChangeMeeting({ room, act, onClose }: { room: string; act: Act; onClose: () => void }) {
  const t = useT()
  const [now, setNow] = useState<Arranged | null>(null)
  useEffect(() => {
    let isWanted = true
    void act.ask<Arranged>(post(`/c/${room}/meeting`)).then(({ ok, value, reason }) => {
      if (!isWanted) return
      if (ok && value) return setNow(value)
      act.say(reason)
      onClose()
    })
    return () => {
      isWanted = false
    }
  }, [room])
  if (now === null) return null
  const first = shapeOf(now)
  const send = async (shape: Shape, span: Span) => {
    const changes = changesOf(first, shape, span)
    if (Object.keys(changes).length === 0) return ''
    const { ok, reason } = await act.ask(post(`/c/${room}/meeting/change`), changes)
    if (ok) act.say(t('meeting.changed'))
    return ok ? '' : reason
  }
  const about = t(now.repeat === '' ? 'meeting.changeAbout' : 'meeting.changeAll')
  return <MeetingForm words={{ title: t('meeting.change'), about, submit: t('save') }} first={first} others={now.others} allDay={now.all_day} isKept act={act} onSend={send} onClose={onClose} />
}
