import { Button, Callout, DateField, Dialog, Form, Row, Select, Text, TextField, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { post } from './generated.ts'
import { DAY_SECONDS, useText } from './model.ts'
import type { Sprint } from './types.ts'

const SPRINT_DAYS = 14
const START_HOUR = 9 * 3600

export type Asked = { kind: 'start' | 'complete' | 'edit' | 'remove'; sprint: Sprint }

type DialogProps = { asked: Asked; others: Sprint[]; running: string[]; counts: { done: number; open: number }; path: `/${string}/sprints`; back: string; onClose: () => void }

function day(offset: number): string {
  return new Date((Math.floor(Date.now() / 1000) + offset * DAY_SECONDS) * 1000).toISOString().slice(0, 10)
}

function seconds(date: string): number | null {
  const parsed = Date.parse(`${date}T00:00:00Z`)
  return /^\d{4}-\d{2}-\d{2}$/.test(date) && !Number.isNaN(parsed) ? parsed / 1000 + START_HOUR : null
}

function Start({ asked, running, path, back, onClose }: DialogProps) {
  const t = useText()
  const { act, error } = useAct()
  const [name, setName] = useState(asked.sprint.name)
  const [goal, setGoal] = useState(asked.sprint.goal)
  const [start, setStart] = useState(() => day(0))
  const [end, setEnd] = useState(() => day(SPRINT_DAYS))
  const from = seconds(start)
  const to = seconds(end)
  const submit = async () => {
    if (from === null || to === null) return
    if (await act('post', post(path), { sprint: { op: 'start', id: asked.sprint.id, name, goal, startsAt: from, endsAt: to }, back })) onClose()
  }
  return (
    <Form onSubmit={() => void submit()}>
      {running.length > 0 ? <Callout tone="info">{t('prj.sprint.alsoRunning', { names: running.join(', ') })}</Callout> : null}
      <TextField label={t('prj.sprint.name')} value={name} onChange={setName} />
      <TextField label={t('prj.sprint.goal')} value={goal} multiline onChange={setGoal} />
      <DateField label={t('prj.sprint.starts')} value={start} onChange={setStart} />
      <DateField label={t('prj.sprint.ends')} value={end} onChange={setEnd} />
      {error ? <Callout tone="danger">{error}</Callout> : null}
      <Row gap={2} align="end">
        <Button variant="text" onPress={onClose}>{t('prj.cancel')}</Button>
        <Button type="submit" variant="filled" disabled={from === null || to === null || to < from || name.trim() === ''}>{t('prj.sprint.start')}</Button>
      </Row>
    </Form>
  )
}

function Complete({ asked, others, counts, path, back, onClose }: DialogProps) {
  const t = useText()
  const { act, error } = useAct()
  const [target, setTarget] = useState('')
  const submit = async () => {
    const moveTo = target === '' ? null : Number(target)
    if (await act('post', post(path), { sprint: { op: 'complete', id: asked.sprint.id, moveTo }, back })) onClose()
  }
  return (
    <Form onSubmit={() => void submit()}>
      <Text>{t('prj.sprint.completeSummary', counts)}</Text>
      <Select label={t('prj.sprint.moveOpen')} value={target} options={[{ value: '', label: t('prj.backlog.title') }, ...others.map((sprint) => ({ value: String(sprint.id), label: sprint.name }))]} onChange={setTarget} />
      {error ? <Callout tone="danger">{error}</Callout> : null}
      <Row gap={2} align="end">
        <Button variant="text" onPress={onClose}>{t('prj.cancel')}</Button>
        <Button type="submit" variant="filled">{t('prj.sprint.complete')}</Button>
      </Row>
    </Form>
  )
}

function Edit({ asked, path, back, onClose }: DialogProps) {
  const t = useText()
  const { act, error } = useAct()
  const [name, setName] = useState(asked.sprint.name)
  const [goal, setGoal] = useState(asked.sprint.goal)
  const [capacity, setCapacity] = useState(String(asked.sprint.capacity ?? ''))
  const room = capacity.trim() === '' ? null : Number(capacity.replace(',', '.'))
  const submit = async () => {
    if (await act('post', post(path), { sprint: { op: 'rename', id: asked.sprint.id, name, goal, capacity: room }, back })) onClose()
  }
  return (
    <Form error={error} onSubmit={() => void submit()}>
      <TextField label={t('prj.sprint.name')} required maxLength={60} value={name} onChange={setName} />
      <TextField label={t('prj.sprint.goal')} multiline value={goal} onChange={setGoal} />
      <TextField label={t('prj.sprint.capacity')} value={capacity} onChange={setCapacity} />
      <Row gap={2} align="end">
        <Button variant="text" onPress={onClose}>{t('prj.cancel')}</Button>
        <Button type="submit" variant="filled" disabled={name.trim() === '' || Number.isNaN(room)}>{t('prj.save')}</Button>
      </Row>
    </Form>
  )
}

function Remove({ asked, path, back, onClose }: DialogProps) {
  const t = useText()
  const { act, error } = useAct()
  const submit = async () => {
    if (await act('post', post(path), { sprint: { op: 'remove', id: asked.sprint.id }, back })) onClose()
  }
  return (
    <>
      <Text>{t('prj.sprint.deleteHint')}</Text>
      {error ? <Callout tone="danger">{error}</Callout> : null}
      <Row gap={2} align="end">
        <Button variant="text" onPress={onClose}>{t('prj.cancel')}</Button>
        <Button variant="danger" onPress={() => void submit()}>{t('prj.sprint.delete')}</Button>
      </Row>
    </>
  )
}

const TITLES = { start: 'prj.sprint.startTitle', complete: 'prj.sprint.completeTitle', edit: 'prj.sprint.editTitle', remove: 'prj.sprint.deleteTitle' } as const
const PARTS = { start: Start, complete: Complete, edit: Edit, remove: Remove } as const

export function SprintDialog(props: DialogProps) {
  const t = useText()
  const { kind, sprint } = props.asked
  const Part = PARTS[kind]
  return (
    <Dialog title={t(TITLES[kind], { name: sprint.name })} open onClose={props.onClose}>
      <Part {...props} />
    </Dialog>
  )
}
