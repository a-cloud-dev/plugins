import { useState, type KeyboardEvent } from 'react'
import { Trash2Icon, XIcon } from 'lucide-react'
import type { Task } from '@/host/api'
import { useUnsaved } from '@/host/useUnsaved'
import { Button, IconButton } from '@/ui/Button'
import { DateField, InlineInput, Properties, Property, Select, TimeField } from '@/ui/kit'
import { Dot } from '@/ui/kit/Dot'
import type { CalendarInfo } from '../engine/model'
import { formatLocalDate } from '../engine/time'
import { useEnv } from '../state/env'
import { choiceForRule } from '../state/repeat'
import type { TaskActions } from '../state/taskActions'
import { dueOn, minutesOf, momentOf } from '../state/taskTimes'
import { clockOf } from './clock'
import { Repeat, type Repeated } from './EditorDetails'
import { signalFor } from './palette'

type Props = { task: Task; calendars: readonly CalendarInfo[]; actions: TaskActions; onMoved: (calendarId: string) => void; onClose: () => void }

function Words({ task, actions, onClose }: Pick<Props, 'task' | 'actions' | 'onClose'>) {
  const { t } = useEnv()
  const [title, setTitle] = useState(task.title)
  const [text, setText] = useState(task.text)
  useUnsaved(title !== task.title || text !== task.text)
  const save = () => {
    if (title !== task.title || text !== task.text) actions.change(task, { title: title.trim(), text })
  }
  const saveOnEscape = (event: KeyboardEvent<HTMLElement>) => {
    if (event.key === 'Escape') save()
  }
  return (
    <div className="flex flex-col gap-2" onBlur={save} onKeyDown={saveOnEscape}>
      <InlineInput
        autoFocus
        width="100%"
        label={t('cal.tasks.name')}
        placeholder={t('cal.tasks.name')}
        value={title}
        onChange={(event) => setTitle(event.target.value)}
        onKeyDown={(event) => {
          if (event.key !== 'Enter' || event.nativeEvent.isComposing) return
          save()
          onClose()
        }}
      />
      <InlineInput multiline width="100%" label={t('cal.description')} placeholder={t('cal.description.add')} value={text} onChange={(event) => setText(event.target.value)} />
    </div>
  )
}

function DueFields({ task, actions }: Pick<Props, 'task' | 'actions'>) {
  const { t, fmt, locale, displayZone } = useEnv()
  const moment = task.due ? momentOf(task.due, displayZone) : null
  const date = moment ? formatLocalDate(moment.day) : null
  const minutes = moment ? minutesOf(moment, displayZone) : null
  const put = (day: string | null, time: number | null) => actions.change(task, { due: day === null ? null : dueOn(day, time, displayZone) })
  return (
    <Property label={t('cal.tasks.due')}>
      <div className="flex flex-wrap items-center gap-2">
        <div className="w-full max-w-40">
          <DateField compact locale={locale} label={t('cal.tasks.due')} openLabel={t('cal.tasks.due')} placeholder={t('cal.tasks.noDate')} value={date} onChange={(day) => put(day, minutes)} />
        </div>
        {date === null ? null : (
          <div className="w-28">
            <TimeField {...clockOf(fmt)} label={t('cal.time')} value={minutes} onChange={(time) => put(date, time)} />
          </div>
        )}
        {date === null ? null : <IconButton small icon={XIcon} label={t(minutes === null ? 'cal.tasks.noDate' : 'cal.tasks.noTime')} onClick={() => put(minutes === null ? null : date, null)} />}
      </div>
    </Property>
  )
}

function RepeatOf({ task, actions }: Pick<Props, 'task' | 'actions'>) {
  const { displayZone } = useEnv()
  const startDate = task.due ? formatLocalDate(momentOf(task.due, displayZone).day) : formatLocalDate(0)
  const [rule] = task.rules
  const [repeat, setRepeat] = useState(rule ? choiceForRule(rule, startDate) : 'none')
  if (task.due === null) return null
  const set = (change: Partial<Repeated>) => {
    if (change.repeat) setRepeat(change.repeat)
    actions.change(task, { rules: change.recurrenceRule ? [change.recurrenceRule] : [] })
  }
  return <Repeat draft={{ repeat, startDate, recurrenceRule: rule }} set={set} />
}

export function TaskEditor({ task, calendars, actions, onMoved, onClose }: Props) {
  const { t } = useEnv()
  const writable = calendars.filter((calendar) => calendar.rights.mayWriteAll)
  const move = (home: string) => {
    if (home === task.calendarId) return
    actions.change(task, {}, home)
    onMoved(home)
  }
  return (
    <div className="flex flex-col gap-2 pb-2 pl-1" onKeyDown={(event) => event.key === 'Escape' && !event.defaultPrevented && onClose()}>
      <Words task={task} actions={actions} onClose={onClose} />
      <Properties>
        <DueFields task={task} actions={actions} />
        <RepeatOf task={task} actions={actions} />
        <Property label={t('cal.calendar')}>
          <Select property label={t('cal.calendar')} value={task.calendarId} onChange={move} options={writable.map((calendar) => ({ value: calendar.id, label: calendar.name, text: calendar.name, icon: <Dot signal={signalFor(calendar.color)} /> }))} />
        </Property>
      </Properties>
      <div className="flex justify-end gap-2">
        <Button icon={Trash2Icon} onClick={() => { actions.remove(task); onClose() }}>{t('cal.delete')}</Button>
        <Button variant="filled" onClick={onClose}>{t('cal.close')}</Button>
      </div>
    </div>
  )
}
