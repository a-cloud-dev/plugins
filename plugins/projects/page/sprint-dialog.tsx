import { Button, Callout, DateField, Dialog, Form, Select, Text, TextField, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { useAct } from './act.ts'
import { post } from './generated.ts'
import { DAY_SECONDS, dayOf, useText } from './model.ts'
import type { Sprint } from './types.ts'

const SPRINT_DAYS = 14
const NEW = 'new'
const START_HOUR = 9 * 3600

export type Asked = { kind: 'start' | 'complete' | 'edit' | 'remove'; sprint: Sprint }

type DialogProps = { asked: Asked; others: Sprint[]; running: string[]; counts: { done: number; open: number }; path: `/${string}/sprints`; back: string; onRemove?: () => void; onClose: () => void }

function day(offset: number): string {
  return new Date((Math.floor(Date.now() / 1000) + offset * DAY_SECONDS) * 1000).toISOString().slice(0, 10)
}

export function seconds(date: string): number | null {
  const parsed = Date.parse(`${date}T00:00:00Z`)
  return /^\d{4}-\d{2}-\d{2}$/.test(date) && !Number.isNaN(parsed) ? parsed / 1000 + START_HOUR : null
}

function Start({ asked, running, path, back, onClose }: DialogProps) {
  const t = useText()
  const { act, error } = useAct()
  const [name, setName] = useState(asked.sprint.name)
  const [goal, setGoal] = useState(asked.sprint.goal)
  const [start, setStart] = useState(() => (asked.sprint.startsAt ? dayOf(asked.sprint.startsAt) : day(0)))
  const [end, setEnd] = useState(() => (asked.sprint.endsAt ? dayOf(asked.sprint.endsAt) : day(SPRINT_DAYS)))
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
      <Buttons label={t('prj.sprint.start')} disabled={from === null || to === null || to < from || name.trim() === ''} onClose={onClose} />
    </Form>
  )
}

function Complete({ asked, others, counts, path, back, onClose }: DialogProps) {
  const t = useText()
  const { act, error } = useAct()
  const [target, setTarget] = useState('')
  const submit = async () => {
    const intoNew = target === NEW
    const moveTo = target === '' || intoNew ? null : Number(target)
    if (await act('post', post(path), { sprint: { op: 'complete', id: asked.sprint.id, moveTo, intoNew }, back })) onClose()
  }
  return (
    <Form onSubmit={() => void submit()}>
      <Text>{t('prj.sprint.completeSummary', counts)}</Text>
      <Select label={t('prj.sprint.moveOpen')} value={target} options={[{ value: '', label: t('prj.backlog.title') }, ...others.map((sprint) => ({ value: String(sprint.id), label: sprint.name })), { value: NEW, label: t('prj.sprint.newOne') }]} onChange={setTarget} />
      {error ? <Callout tone="danger">{error}</Callout> : null}
      <Buttons label={t('prj.sprint.complete')} onClose={onClose} />
    </Form>
  )
}

function kept(date: string, before: number | null): number | null {
  return before !== null && dayOf(before) === date ? before : seconds(date)
}

function Edit({ asked, path, back, onRemove, onClose }: DialogProps) {
  const t = useText()
  const { act, error } = useAct()
  const [name, setName] = useState(asked.sprint.name)
  const [goal, setGoal] = useState(asked.sprint.goal)
  const [capacity, setCapacity] = useState(String(asked.sprint.capacity ?? ''))
  const [start, setStart] = useState(asked.sprint.startsAt ? dayOf(asked.sprint.startsAt) : '')
  const [end, setEnd] = useState(asked.sprint.endsAt ? dayOf(asked.sprint.endsAt) : '')
  const [from, to] = [kept(start, asked.sprint.startsAt), kept(end, asked.sprint.endsAt)]
  const isPlain = start === '' && end === '' && asked.sprint.state !== 'active'
  const isWrong = !isPlain && (from === null || to === null || to < from)
  const room = capacity.trim() === '' ? null : Number(capacity.replace(',', '.'))
  const submit = async () => {
    if (await act('post', post(path), { sprint: { op: 'rename', id: asked.sprint.id, name, goal, capacity: room, span: from === null || to === null ? null : { startsAt: from, endsAt: to } }, back })) onClose()
  }
  return (
    <Form error={error} onSubmit={() => void submit()}>
      <TextField label={t('prj.sprint.name')} required maxLength={60} value={name} onChange={setName} />
      <TextField label={t('prj.sprint.goal')} multiline value={goal} onChange={setGoal} />
      <TextField label={t('prj.sprint.capacity')} value={capacity} onChange={setCapacity} />
      <DateField label={t('prj.sprint.starts')} value={start} onChange={setStart} />
      <DateField label={t('prj.sprint.ends')} value={end} onChange={setEnd} />
      <Buttons label={t('prj.save')} disabled={name.trim() === '' || Number.isNaN(room) || isWrong} onClose={onClose}>
        {onRemove ? <Button variant="text" onPress={onRemove}>{t('prj.sprint.delete')}</Button> : null}
      </Buttons>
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
      <Buttons label={t('prj.sprint.delete')} danger onYes={() => void submit()} onClose={onClose} />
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
