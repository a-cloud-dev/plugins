import { Button, Callout, Form, List, ListItem, Row, Section, SidePanel, Stack, Text, TextField, useState } from '@a-cloud/ui'
import type { CalendarInfo } from '@/engine/model'
import { formatLocalDate } from '@/engine/time'
import type { QuickParse } from '@/nlp/parse'
import { useEnv, useTaskState } from '@/state/env'
import { ruleText } from '@/state/repeatText'
import type { TaskActions } from '@/state/taskActions'
import { groupsOf, keyOf, momentOf, TASK_GROUPS, wishFrom, type TaskGroup } from '@/state/taskTimes'
import { dueWords } from '@/state/taskWords'
import type { Task } from '@/host/api'
import type { Signal } from '@/theme/signal'
import { TaskFields } from './TaskFields.tsx'

type Props = {
  calendars: readonly CalendarInfo[]
  signals: ReadonlyMap<string, Signal>
  chosen: string | null
  home: string
  typed: string
  actions: TaskActions
  parse: (text: string) => QuickParse
  onType: (text: string) => void
  onChoose: (key: string | null) => void
  onDraft: (isUnsaved: boolean) => void
  onClose: () => void
}

const LONGEST = 500
const LONGEST_NOTE = 140

function Add({ home, typed, actions, parse, onType }: Pick<Props, 'home' | 'typed' | 'actions' | 'parse' | 'onType'>) {
  const env = useEnv()
  const { t, fmt, locale, displayZone } = env
  const wish = typed.trim() ? wishFrom(parse(typed), typed, displayZone) : null
  const [rule] = wish?.rules ?? []
  const day = wish?.due ? formatLocalDate(momentOf(wish.due, displayZone).day) : ''
  const repeats = rule ? ` · ${ruleText(rule, day, { t, fmt, locale })}` : ''
  const hint = wish?.due ? `${t('cal.tasks.adding', { when: dueWords(wish.due, env) })}${repeats}` : t('cal.tasks.hint')
  const add = () => {
    if (!wish) return
    actions.add(home, wish)
    onType('')
  }
  return (
    <Form label={t('cal.tasks.add')} onSubmit={add}>
      <Stack gap={2}>
        <TextField autoFocus label={t('cal.tasks.add')} hint={hint.slice(0, LONGEST)} value={typed} maxLength={LONGEST} onChange={onType} />
        {wish === null ? null : <Row align="end"><Button variant="filled" type="submit">{t('cal.sub.add')}</Button></Row>}
      </Stack>
    </Form>
  )
}

function Tick({ task, group, props }: { task: Task; group: TaskGroup; props: Props }) {
  const env = useEnv()
  const { t } = env
  const { actions, chosen, onChoose } = props
  const mayEdit = actions.mayEdit(task)
  const isChosen = keyOf(task) === chosen
  const when = task.due ? dueWords(task.due, env) : ''
  const note = isChosen && !mayEdit ? task.text : task.text.replace(/\s+/g, ' ').slice(0, LONGEST_NOTE)
  const isDone = task.doneAt !== null
  return (
    <ListItem
      id={keyOf(task).slice(0, 200)}
      title={task.title.slice(0, LONGEST) || t('cal.noTitle')}
      {...(note && !(isChosen && mayEdit) ? { description: note.slice(0, LONGEST) } : {})}
      struck={isDone}
      selected={isChosen}
      {...(mayEdit ? { checked: isDone, onCheck: () => actions.toggle(task) } : {})}
      trailing={[
        ...(when ? [{ kind: 'text' as const, text: when, ...(group === 'overdue' ? { tone: 'danger' as const } : { tone: 'muted' as const }) }] : []),
        ...(task.rules.length > 0 ? [{ kind: 'icon' as const, icon: 'refresh' as const, label: t('cal.recurring') }] : []),
      ]}
      onPress={() => onChoose(isChosen ? null : keyOf(task))}
      {...(isChosen && mayEdit ? { below: <TaskFields task={task} calendars={props.calendars} signals={props.signals} actions={actions} onChoose={onChoose} onDraft={props.onDraft} /> } : {})}
    />
  )
}

function Group({ group, tasks, props }: { group: TaskGroup; tasks: readonly Task[]; props: Props }) {
  const { t } = useEnv()
  const [isOpen, setOpen] = useState(group !== 'done')
  if (tasks.length === 0) return null
  const name = `${t(`cal.tasks.group.${group}`)} · ${tasks.length}`
  const isShown = isOpen || tasks.some((task) => keyOf(task) === props.chosen)
  const list = <List label={name}>{tasks.map((task) => <Tick key={keyOf(task)} task={task} group={group} props={props} />)}</List>
  if (group !== 'done') return <Section title={name}>{list}</Section>
  return (
    <Stack gap={2}>
      <Button variant="quiet" expanded={isShown} onPress={() => setOpen(!isShown)}>{name}</Button>
      {isShown ? list : null}
    </Stack>
  )
}

export function Tasks(props: Props) {
  const { t, tasks: store, displayZone, now } = useEnv()
  const { tasks, loading } = useTaskState(store)
  const visible = new Set(props.calendars.filter((calendar) => calendar.isVisible).map(({ id }) => id))
  const shown = tasks.filter((task) => visible.has(task.calendarId) || keyOf(task) === props.chosen)
  const groups = groupsOf(shown, displayZone, now)
  return (
    <SidePanel label={t('cal.tasks')} onClose={props.onClose}>
      <Stack gap={4}>
        {props.home ? <Add home={props.home} typed={props.typed} actions={props.actions} parse={props.parse} onType={props.onType} /> : null}
        {loading === 'loading' && shown.length === 0 ? <List loading label={t('cal.loading')} /> : null}
        {loading === 'failed' ? (
          <Callout tone="danger" title={t('cal.tasks.failed')}>
            <Button onPress={() => void store.load()}>{t('cal.load.retry')}</Button>
          </Callout>
        ) : null}
        {loading === 'ready' && shown.length === 0 ? <Text tone="muted">{t('cal.tasks.none')}</Text> : null}
        {TASK_GROUPS.map((group) => <Group key={group} group={group} tasks={groups.get(group) ?? []} props={props} />)}
      </Stack>
    </SidePanel>
  )
}
