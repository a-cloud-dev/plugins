import { useEffect, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import { newKey, type Act, type Outcome } from '../shared/act.ts'
import { nextHalfHour, zoneHere, type Drawn, type Span } from '../shared/meeting.ts'
import type { FreeLine } from '../shared/free.ts'
import { MeetingForm, type Shape } from './MeetingForm.tsx'

export function NewMeeting({ act, drawn, onClose }: { act: Act; drawn?: Drawn; onClose: () => void }) {
  const t = useT()
  const [key] = useState(newKey)
  const [first] = useState<Shape>(() => {
    const { day, time } = drawn ?? nextHalfHour()
    return { title: '', about: '', people: [], day, time, minutes: String(drawn?.minutes ?? 30), repeat: '' }
  })
  const plan = async ({ title, about, people, repeat }: Shape, span: Span) => {
    const { ok, reason } = await act.ask<Outcome>(post('/meetings'), { title, about, people, ...span, zone: zoneHere(), repeat: repeat ?? '', key })
    if (ok) act.go('/meetings')
    return ok ? '' : reason
  }
  return <MeetingForm words={{ title: t('meeting.new'), about: t('meeting.about'), submit: t('meeting.plan') }} first={first} act={act} onSend={plan} onClose={onClose} />
}

const HOUR_MS = 3_600_000

export function PlanAnywhere({ act, onClose }: { act: Act; onClose: () => void }) {
  const [canPlan, setCanPlan] = useState(false)
  useEffect(() => {
    const now = Date.now()
    const span = { people: [], start: new Date(now).toISOString(), end: new Date(now + HOUR_MS).toISOString() }
    void act.ask<FreeLine[] | null>(post('/meetings/free'), span).then(({ ok, value }) => {
      if (!ok || value) return setCanPlan(true)
      onClose()
      act.go('/meetings')
    })
  }, [])
  return canPlan ? <NewMeeting act={act} onClose={onClose} /> : null
}
