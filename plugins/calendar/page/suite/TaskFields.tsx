import { Button, DateField, IconButton, Row, Select, Stack, TextField, TimeField, useState } from '@a-cloud/ui'
import type { CalendarInfo } from '@/app/engine/model'
import { formatLocalDate } from '@/app/engine/time'
import { useEnv } from '@/app/state/env'
import { choiceForRule } from '@/app/state/repeat'
import type { TaskActions } from '@/app/state/taskActions'
import { dueOn, keyOf, minutesOf, momentOf } from '@/app/state/taskTimes'
import type { Task } from '@/host/api'
import type { Signal } from '@/ui/theme/signal'
import { EditorRepeat, type Repeated } from './EditorRepeat.tsx'
import { clockOf, minutesIn } from './minutes.ts'

type Props = { task: Task; calendars: readonly CalendarInfo[]; signals: ReadonlyMap<string, Signal>; actions: TaskActions; onChoose: (key: string | null) => void }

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

export function TaskFields({ task, calendars, signals, actions, onChoose }: Props) {
  const { t } = useEnv()
  const writable = calendars.filter((calendar) => calendar.rights.mayWriteAll)
  const move = (home: string) => {
    if (home === task.calendarId) return
    actions.change(task, {}, home)
    onChoose(keyOf({ ...task, calendarId: home }))
  }
  return (
    <Stack gap={3}>
      <TextField label={t('cal.tasks.name')} value={task.title} maxLength={LONGEST_TITLE} onCommit={(title) => title.trim() !== task.title && actions.change(task, { title: title.trim(), text: task.text })} />
      <Due task={task} actions={actions} />
      <Repeats task={task} actions={actions} />
      <TextField multiline label={t('cal.description')} placeholder={t('cal.description.add')} value={task.text} onCommit={(text) => text !== task.text && actions.change(task, { title: task.title, text })} />
      <Select label={t('cal.calendar')} value={task.calendarId} options={writable.map(({ id, name }) => ({ value: id, label: name, signal: signals.get(id) ?? 'blue' }))} onChange={move} />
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
