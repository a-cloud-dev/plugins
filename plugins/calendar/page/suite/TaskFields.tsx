import { Button, DateField, IconButton, Row, Select, Stack, TextField, TimeField, useEffect, useRef, useState } from '@a-cloud/ui'
import type { CalendarInfo } from '@/engine/model'
import { formatLocalDate } from '@/engine/time'
import { useEnv } from '@/state/env'
import { choiceForRule } from '@/state/repeat'
import type { TaskActions } from '@/state/taskActions'
import { dueOn, keyOf, minutesOf, momentOf } from '@/state/taskTimes'
import type { Task } from '@/host/api'
import type { Signal } from '@/theme/signal'
import { EditorRepeat, type Repeated } from './EditorRepeat.tsx'
import { clockOf, minutesIn } from './minutes.ts'

type Props = { task: Task; lists: readonly CalendarInfo[]; signals: ReadonlyMap<string, Signal>; actions: TaskActions; onChoose: (key: string | null) => void; onDraft: (isUnsaved: boolean) => void; onSubtask: (() => void) | null }

const LONGEST_TITLE = 500

function Due({ task, actions }: Pick<Props, 'task' | 'actions'>) {
  const { t, prefs, displayZone } = useEnv()
  const moment = task.due ? momentOf(task.due, displayZone) : null
  const date = moment ? formatLocalDate(moment.day) : null
  const minutes = moment ? minutesOf(moment, displayZone) : null
  const put = (day: string | null, time: number | null) => actions.change(task, { due: day === null ? null : dueOn(day, time, displayZone) })
  return (
    <Row gap={2}>
      <DateField label={t('cal.tasks.due')} value={date ?? ''} onChange={(day) => put(day === '' ? null : day, day === '' ? null : minutes)} />
      {date === null ? null : <TimeField clock={prefs.clock} label={t('cal.time')} value={minutes === null ? '' : clockOf(minutes)} onChange={(time) => put(date, time === '' ? null : minutesIn(time))} />}
      {date === null ? null : <IconButton icon="close" label={t(minutes === null ? 'cal.tasks.noDate' : 'cal.tasks.noTime')} onPress={() => put(minutes === null ? null : date, null)} />}
    </Row>
  )
}

function Repeats({ task, actions }: Pick<Props, 'task' | 'actions'>) {
  const { displayZone } = useEnv()
  const startDate = task.due ? formatLocalDate(momentOf(task.due, displayZone).day) : formatLocalDate(0)
  const [rule] = task.rules
  const [repeat, setRepeat] = useState(rule ? choiceForRule(rule, startDate) : 'none')
  if (task.due === null) return null
  const set = (change: Partial<Repeated>) => {
    if (change.repeat) setRepeat(change.repeat)
    actions.change(task, { rules: change.recurrenceRule ? [change.recurrenceRule] : [] })
  }
  return <EditorRepeat draft={{ repeat, startDate, ...(rule ? { recurrenceRule: rule } : {}) }} set={set} />
}

type Words = Pick<Task, 'title' | 'text'>

const nothing = (): void => undefined

function useWords(task: Task, { actions, onDraft }: Pick<Props, 'actions' | 'onDraft'>) {
  const [typed, setTyped] = useState<Partial<Words>>({})
  const { title, text }: Words = { title: task.title, text: task.text, ...typed }
  const isUnsaved = title.trim() !== task.title || text !== task.text
  const commit = (change: Partial<Words>) => {
    const next = { title, text, ...change }
    const words = { ...next, title: next.title.trim() }
    setTyped({})
    leave.current = nothing
    if (words.title !== task.title || words.text !== task.text) actions.change(task, words)
  }
  const leave = useRef(nothing)
  leave.current = isUnsaved ? () => commit({}) : nothing
  useEffect(() => {
    onDraft(isUnsaved)
    return () => onDraft(false)
  }, [isUnsaved])
  useEffect(() => () => leave.current(), [])
  return { title, text, type: (change: Partial<Words>) => setTyped({ ...typed, ...change }), commit }
}

export function TaskFields({ task, lists, signals, actions, onChoose, onDraft, onSubtask }: Props) {
  const { t } = useEnv()
  const words = useWords(task, { actions, onDraft })
  const writable = lists.filter((list) => list.rights.mayWriteAll)
  const move = (home: string) => {
    if (home === task.calendarId) return
    actions.place(task, { list: home, parent: null, before: null }, writable.find((list) => list.id === home)?.name ?? '')
    onChoose(keyOf({ ...task, calendarId: home }))
  }
  return (
    <Stack gap={3}>
      <TextField label={t('cal.tasks.name')} value={words.title} maxLength={LONGEST_TITLE} onChange={(title) => words.type({ title })} onCommit={(title) => words.commit({ title })} />
      <Due task={task} actions={actions} />
      <Repeats task={task} actions={actions} />
      <TextField multiline label={t('cal.description')} placeholder={t('cal.description.add')} value={words.text} onChange={(text) => words.type({ text })} onCommit={(text) => words.commit({ text })} />
      <Select label={t('cal.tasks.list')} value={task.calendarId} options={writable.map(({ id, name }) => ({ value: id, label: name, signal: signals.get(id) ?? 'blue' }))} onChange={move} />
      {onSubtask ? <Row><Button variant="quiet" onPress={onSubtask}>{t('cal.tasks.addSubtask')}</Button></Row> : null}
      <Row align="end" gap={2}>
        <Button
          onPress={() => {
            actions.remove(task)
            onChoose(null)
          }}
        >
          {t('cal.delete')}
        </Button>
        <Button onPress={() => onChoose(null)}>{t('cal.close')}</Button>
      </Row>
    </Stack>
  )
}
