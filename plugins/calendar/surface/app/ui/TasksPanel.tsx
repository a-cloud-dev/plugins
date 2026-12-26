import { useState } from 'react'
import { PlusIcon, RepeatIcon, XIcon } from 'lucide-react'
import type { Task } from '@/host/api'
import { useUnsaved } from '@/host/useUnsaved'
import { Button, IconButton } from '@/ui/Button'
import { cn } from '@/ui/cn'
import { useIsPhone } from '@/ui/hooks/useMediaQuery'
import { InlineInput, RowButton } from '@/ui/kit'
import { RoundCheck } from '@/ui/kit/RoundCheck'
import { ResizablePane } from '@/ui/ResizablePane'
import type { CalendarInfo } from '../engine/model'
import type { QuickParse } from '../nlp/parse'
import { useEnv, useTaskState } from '../state/env'
import { formatLocalDate } from '../engine/time'
import { ruleText } from '../state/repeatText'
import type { TaskActions } from '../state/taskActions'
import { groupsOf, keyOf, momentOf, TASK_GROUPS, wishFrom, type TaskGroup } from '../state/taskTimes'
import { dueWords } from '../state/taskWords'
import { DEFAULT_COLOR, signalFor } from './palette'
import { TaskEditor } from './TaskEditor'

type Props = {
  calendars: readonly CalendarInfo[]
  chosen: string | null
  home: string
  actions: TaskActions
  parse: (text: string) => QuickParse
  onChoose: (key: string | null) => void
  onClose: () => void
}

function AddTask({ home, actions, parse, autoFocus }: Pick<Props, 'home' | 'actions' | 'parse'> & { autoFocus: boolean }) {
  const env = useEnv()
  const { t, fmt, locale, displayZone } = env
  const [typed, setTyped] = useState('')
  useUnsaved(typed.trim() !== '')
  const wish = typed.trim() ? wishFrom(parse(typed), typed, displayZone) : null
  const [rule] = wish?.rules ?? []
  const day = wish?.due ? formatLocalDate(momentOf(wish.due, displayZone).day) : ''
  const repeats = rule ? ` · ${ruleText(rule, day, { t, fmt, locale })}` : ''
  const hint = wish === null ? t('cal.tasks.hint') : `${wish.due ? `${t('cal.tasks.adding', { when: dueWords(wish.due, env) })}${repeats}. ` : ''}${t('cal.tasks.enter')}`
  const add = () => {
    if (!wish) return
    actions.add(home, wish)
    setTyped('')
  }
  return (
    <div className="flex flex-col gap-1">
      <InlineInput
        autoFocus={autoFocus}
        width="100%"
        label={t('cal.tasks.add')}
        placeholder={t('cal.tasks.add')}
        value={typed}
        onChange={(event) => setTyped(event.target.value)}
        onKeyDown={(event) => event.key === 'Enter' && !event.nativeEvent.isComposing && add()}
        endAdornment={<IconButton small icon={PlusIcon} label={t('cal.tasks.add')} disabled={wish === null} onClick={add} />}
      />
      <p className="text-xs text-muted-foreground" aria-live="polite">{hint}</p>
    </div>
  )
}

function Row({ task, group, isChosen, props }: { task: Task; group: TaskGroup; isChosen: boolean; props: Props }) {
  const env = useEnv()
  const { t } = env
  const { actions, calendars, onChoose } = props
  const calendar = calendars.find((candidate) => candidate.id === task.calendarId)
  const title = task.title || t('cal.noTitle')
  const mayEdit = actions.mayEdit(task)
  const isDone = task.doneAt !== null
  const when = task.due ? dueWords(task.due, env) : ''
  return (
    <li className="border-b border-border last:border-0">
      <div className="flex items-start gap-1 py-1">
        <RoundCheck checked={isDone} label={t(isDone ? 'cal.tasks.reopen' : 'cal.tasks.finish', { title })} signal={signalFor(calendar?.color ?? DEFAULT_COLOR)} disabled={!mayEdit} onChange={() => actions.toggle(task)} />
        <RowButton className="flex-col items-start justify-center gap-0" aria-expanded={isChosen} onClick={() => onChoose(isChosen ? null : keyOf(task))}>
          <span className={cn('block w-full wrap-anywhere', isDone && 'text-muted-foreground line-through')}>{title}</span>
          {when ? (
            <span className={cn('flex items-center gap-1 text-xs text-muted-foreground', group === 'overdue' && 'text-destructive')}>
              {when}
              {task.rules.length > 0 ? <RepeatIcon role="img" aria-label={t('cal.recurring')} className="size-3" /> : null}
            </span>
          ) : null}
          {task.text && !isChosen ? <span className="line-clamp-2 w-full text-xs wrap-anywhere text-muted-foreground">{task.text}</span> : null}
        </RowButton>
      </div>
      {isChosen && mayEdit ? <TaskEditor task={task} calendars={calendars} actions={actions} onMoved={(calendarId) => onChoose(keyOf({ ...task, calendarId }))} onClose={() => onChoose(null)} /> : null}
      {isChosen && !mayEdit && task.text ? <p className="pb-2 pl-10 text-sm wrap-anywhere whitespace-pre-wrap">{task.text}</p> : null}
    </li>
  )
}

function Group({ group, tasks, props }: { group: TaskGroup; tasks: readonly Task[]; props: Props }) {
  const { t } = useEnv()
  const isChosenHere = tasks.some((task) => keyOf(task) === props.chosen)
  const [isOpen, setOpen] = useState(group !== 'done' || isChosenHere)
  if (tasks.length === 0) return null
  const name = `${t(`cal.tasks.group.${group}`)} · ${tasks.length}`
  const list = <ul>{tasks.map((task) => <Row key={task.uid} task={task} group={group} isChosen={keyOf(task) === props.chosen} props={props} />)}</ul>
  return (
    <section aria-label={name}>
      <h3 className={cn('text-xs font-medium text-muted-foreground', group === 'overdue' && 'text-destructive')}>
        {group === 'done' ? <RowButton className="-mx-1 text-xs text-muted-foreground" aria-expanded={isOpen} onClick={() => setOpen(!isOpen)}>{name}</RowButton> : name}
      </h3>
      {isOpen ? list : null}
    </section>
  )
}

export function TasksPanel(props: Props) {
  const { t, tasks: store, displayZone, now } = useEnv()
  const { tasks, loading } = useTaskState(store)
  const narrow = useIsPhone()
  const visible = new Set(props.calendars.filter((calendar) => calendar.isVisible).map((calendar) => calendar.id))
  const shown = tasks.filter((task) => visible.has(task.calendarId) || keyOf(task) === props.chosen)
  const groups = groupsOf(shown, displayZone, now)
  return (
    <ResizablePane storageKey="calendar-tasks" side="right" defaultWidth={352} minWidth={280} maxWidth={560} disabled={narrow} aria-label={t('cal.tasks')} className="h-full w-full border-l border-border bg-background md:w-88">
      <div className="flex h-toolbar shrink-0 items-center border-b border-border pr-2 pl-4">
        <h2 className="flex-1 text-base font-semibold">{t('cal.tasks')}</h2>
        <IconButton small icon={XIcon} label={t('cal.close')} onClick={props.onClose} />
      </div>
      <div className="scroll-thin flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-4">
        {props.home ? <AddTask home={props.home} actions={props.actions} parse={props.parse} autoFocus={props.chosen === null} /> : null}
        {loading === 'loading' ? <p role="status" className="text-sm text-muted-foreground">{t('cal.loading')}</p> : null}
        {loading === 'failed' ? (
          <div role="alert" className="flex items-center justify-between gap-2 text-sm">
            {t('cal.tasks.failed')}
            <Button onClick={() => void store.load()}>{t('cal.load.retry')}</Button>
          </div>
        ) : null}
        {loading === 'ready' && shown.length === 0 ? <p role="status" className="text-sm text-muted-foreground">{t('cal.tasks.none')}</p> : null}
        {TASK_GROUPS.map((group) => <Group key={group} group={group} tasks={groups.get(group) ?? []} props={props} />)}
      </div>
    </ResizablePane>
  )
}
