import { Button, Dialog, Form, Row, Text, ToggleChip, useCall, useState } from '@a-cloud/ui'
import { useRefusal } from './act.ts'
import { Buttons } from './ask.tsx'
import { put } from './generated.ts'
import { nameOfDay, useText, WEEK } from './model.ts'
import type { FilterView } from './types.ts'

const WORKDAYS = [0, 1, 2, 3, 4]

export function FilterDays({ filter, onDone, onClose }: { filter: FilterView; onDone: (days: number[]) => void; onClose: () => void }) {
  const t = useText()
  const call = useCall()
  const refusal = useRefusal()
  const held = filter.days ?? []
  const [days, setDays] = useState(held.length === 0 ? WORKDAYS : held)
  const [error, setError] = useState('')
  const toggle = (day: number, on: boolean) => setDays(on ? [...days, day] : days.filter((entry) => entry !== day))
  const send = async (wanted: number[]) => {
    const refused = refusal((await call('put', put(`/filters/${filter.id}/subscription`), { days: wanted })).errors)
    if (refused === undefined) return onDone(wanted)
    setError(refused)
  }
  return (
    <Dialog title={t('prj.subscribe.title', { name: filter.name })} open onClose={onClose}>
      <Form error={error} onSubmit={() => void send(days)}>
        <Text tone="muted">{t('prj.subscribe.hint')}</Text>
        <Row gap={2} wrap>
          {WEEK.map((day) => <ToggleChip key={day} label={nameOfDay(day, t)} pressed={days.includes(day)} onChange={(on) => toggle(day, on)} />)}
        </Row>
        <Buttons label={t('prj.save')} disabled={days.length === 0} onClose={onClose}>
          {held.length === 0 ? null : <Button variant="text" onPress={() => void send([])}>{t('prj.subscribe.end')}</Button>}
        </Buttons>
      </Form>
    </Dialog>
  )
}
