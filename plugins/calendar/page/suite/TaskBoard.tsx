import { Button, Form, List, ListItem, Row, Stack, Text, TextField, useNarrow, useState } from '@a-cloud/ui'
import type { ReactNode } from 'react'
import { canEdit, type CalendarInfo } from '@/engine/model'
import { useEnv, useTaskState } from '@/state/env'
import type { TaskActions } from '@/state/taskActions'
import { groupOf, keyOf } from '@/state/taskTimes'
import { doneRows, openRows, spotOf, type TaskRow } from '@/state/taskTree'
import { dueWords } from '@/state/taskWords'
import type { Task } from '@/host/api'
import type { Signal } from '@/theme/signal'
import { AddLine, type AddProps } from './AddLine.tsx'
import { ListMenu, useSort } from './ListMenu.tsx'
import { TaskFields } from './TaskFields.tsx'

export type BoardProps = {
  lists: readonly CalendarInfo[]
  signals: ReadonlyMap<string, Signal>
  chosen: string | null
  actions: TaskActions
  isStarredOnly: boolean
  onChoose: (key: string | null) => void
  onDraft: (isUnsaved: boolean) => void
  adding: string | null
  onAdd: (list: string | null) => void
  line: Omit<AddProps, 'actions'>
}

const LONGEST = 500
const LONGEST_NOTE = 140

type ItemProps = { row: TaskRow; rows: readonly TaskRow[]; board: BoardProps; isAdding: boolean; onAdding: (key: string | null) => void }

function Subtask({ row: { task }, board, onAdding }: ItemProps) {
  const { t } = useEnv()
  const [title, setTitle] = useState('')
  const add = () => {
    if (!title.trim()) return
    board.actions.add(task.calendarId, { title: title.trim() }, task.uid)
    setTitle('')
  }
  return (
    <Form label={t('cal.tasks.addSubtask')} onSubmit={add}>
      <Stack gap={2}>
        <TextField autoFocus label={t('cal.tasks.subtask')} value={title} maxLength={LONGEST} onChange={setTitle} />
        <Row align="end" gap={2}>
          <Button onPress={() => onAdding(null)}>{t('cal.close')}</Button>
          <Button variant="filled" type="submit">{t('cal.sub.add')}</Button>
        </Row>
      </Stack>
    </Form>
  )
}

function useRowActions({ row: { task, isSub }, rows, board, onAdding }: ItemProps) {
  const { t } = useEnv()
  const isNarrow = useNarrow()
  const { actions } = board
  if (!actions.mayEdit(task)) return []
  const at = rows.findIndex((row) => keyOf(row.task) === keyOf(task))
  const above = rows.slice(0, at).findLast((row) => !row.isSub)?.task
  const hasBelow = rows[at + 1]?.isSub === true
  const nextTop = rows.slice(at + 1).find((row) => !row.isSub)?.task
  const list = task.calendarId
  const isOpen = task.doneAt === null
  const star = { id: 'star', icon: 'star' as const, label: t(task.isStarred ? 'cal.tasks.unstar' : 'cal.tasks.star'), pressed: task.isStarred, run: () => actions.star(task) }
  const sub = isNarrow && isOpen && !isSub ? [{ id: 'subtask', icon: 'subtask' as const, label: t('cal.tasks.addSubtask'), pressed: false, run: () => onAdding(keyOf(task)) }] : []
  const indent = above && !isSub && !hasBelow ? [{ id: 'indent', icon: 'arrow-right' as const, label: t('cal.tasks.indent'), pressed: false, run: () => actions.place(task, { list, parent: above.uid, before: null }) }] : []
  const outdent = isSub ? [{ id: 'outdent', icon: 'arrow-left' as const, label: t('cal.tasks.outdent'), pressed: false, run: () => actions.place(task, { list, parent: null, before: nextTop?.uid ?? null }) }] : []
  const drop = {
    id: 'delete',
    icon: 'trash' as const,
    label: t('cal.delete'),
    pressed: false,
    danger: true,
    run: () => {
      actions.remove(task)
      if (keyOf(task) === board.chosen) board.onChoose(null)
    },
  }
  return [...sub, ...(isOpen ? [...indent, ...outdent] : []), drop, star]
}

function Item(props: ItemProps) {
  const { row: { task, isSub }, board, isAdding, onAdding } = props
  const env = useEnv()
  const { t, displayZone, now } = env
  const { actions, chosen, onChoose } = board
  const offered = useRowActions(props)
  const mayEdit = actions.mayEdit(task)
  const isChosen = keyOf(task) === chosen
  const isDone = task.doneAt !== null
  const when = task.due ? dueWords(task.due, env) : ''
  const isOverdue = !isDone && groupOf(task, displayZone, now) === 'overdue'
  const facts = [when, task.rules.length > 0 ? t('cal.recurring') : ''].filter(Boolean).join(' · ')
  const note = isChosen && !mayEdit ? task.text : task.text.replace(/\s+/g, ' ').slice(0, LONGEST_NOTE)
  const addSubtask = task.parent === null && !isDone ? () => onAdding(keyOf(task)) : null
  const fields = isChosen && mayEdit && !isAdding ? <TaskFields task={task} lists={board.lists} signals={board.signals} actions={actions} onChoose={onChoose} onDraft={board.onDraft} onSubtask={addSubtask} /> : null
  const below = isAdding ? <Subtask {...props} /> : fields
  return (
    <ListItem
      id={keyOf(task).slice(0, 200)}
      title={task.title.slice(0, LONGEST) || t('cal.noTitle')}
      {...(note && !(isChosen && mayEdit) ? { description: note.slice(0, LONGEST) } : {})}
      {...(facts ? { meta: facts.slice(0, LONGEST) } : {})}
      {...(isOverdue ? { trailing: [{ kind: 'text' as const, text: t('cal.tasks.group.overdue'), tone: 'danger' as const }] } : {})}
      {...(isSub ? { leading: [{ kind: 'sign' as const, icon: 'subtask' as const }] } : {})}
      struck={isDone}
      oneLine
      {...(isChosen ? { expanded: true } : {})}
      {...(mayEdit ? { checked: isDone, onCheck: () => actions.toggle(task) } : {})}
      actions={offered.map(({ run: _run, ...action }) => action)}
      onAction={(id) => offered.find((action) => action.id === id)?.run()}
      onPress={() => {
        onAdding(null)
        onChoose(isChosen ? null : keyOf(task))
      }}
      {...(below ? { below } : {})}
    />
  )
}

type BlockProps = { list: CalendarInfo; board: BoardProps; isAddable: boolean; picker?: ReactNode }

export function ListBlock({ list, board, isAddable, picker }: BlockProps) {
  const { t, tasks: store, displayZone } = useEnv()
  const { tasks } = useTaskState(store)
  const [isDoneOpen, setDoneOpen] = useState(false)
  const [adding, setAdding] = useState<string | null>(null)
  const sorting = useSort(list.id)
  const { isStarredOnly, chosen, actions } = board
  const mine = tasks.filter((task) => task.calendarId === list.id)
  const wanted = (rows: readonly TaskRow[]) => (isStarredOnly ? rows.filter((row) => row.task.isStarred) : rows)
  const open = wanted(openRows(mine, sorting.sort, displayZone))
  const done = wanted(doneRows(mine))
  const isShown = isDoneOpen || done.some((row) => keyOf(row.task) === chosen)
  const name = list.name.slice(0, LONGEST)
  const isWritable = canEdit(list)
  if (isStarredOnly && open.length === 0 && done.length === 0) return null
  const item = (rows: readonly TaskRow[]) => (row: TaskRow) => (
    <Item key={keyOf(row.task)} row={row} rows={rows} board={board} isAdding={adding === keyOf(row.task)} onAdding={setAdding} />
  )
  const move = ({ items, list: target, before }: { items: string[]; list: string; before: string | null }) => {
    const moving = tasks.find((task) => keyOf(task) === items[0])
    if (!moving) return
    const rows = openRows(tasks.filter((task) => task.calendarId === target), 'manual', displayZone)
    const spot = spotOf(rows, tasks, moving, target, before)
    if (!spot) return
    const named = board.lists.find((one) => one.id === target)?.name ?? ''
    actions.place(moving, spot, target === moving.calendarId ? null : named)
  }
  const isMovable = sorting.sort === 'manual' && !isStarredOnly && isWritable
  const isAdding = board.adding === list.id
  return (
    <Stack gap={1}>
      <Row align="between" cross="center" stays>
        {picker ?? <Text size="large">{name}</Text>}
        <ListMenu list={list} lists={board.lists} actions={actions} sorting={sorting} />
      </Row>
      {isAdding && isWritable ? <AddLine {...board.line} actions={actions} list={list.id} onClose={() => board.onAdd(null)} /> : null}
      {!isAdding && isWritable && isAddable ? <Row><Button variant="quiet" onPress={() => board.onAdd(list.id)}>{`+ ${t('cal.tasks.add')}`}</Button></Row> : null}
      <List group="tasks" id={list.id} label={name} empty={t('cal.tasks.empty')} {...(isMovable ? { onMove: move } : {})}>
        {open.map(item(open))}
      </List>
      {done.length === 0 ? null : (
        <Row>
          <Button variant="quiet" expanded={isShown} onPress={() => setDoneOpen(!isShown)}>{t('cal.tasks.done', { n: done.length })}</Button>
        </Row>
      )}
      {isShown && done.length > 0 ? <List label={t('cal.tasks.done', { n: done.length })}>{done.map(item(done))}</List> : null}
    </Stack>
  )
}

export function shownOf(board: BoardProps, tasks: readonly Task[]): CalendarInfo[] {
  return board.lists.filter((list) => list.isVisible || tasks.some((task) => task.calendarId === list.id && keyOf(task) === board.chosen))
}

export function TaskBoard({ columns, ...board }: BoardProps & { columns: boolean }) {
  const { t, tasks: store } = useEnv()
  const { tasks } = useTaskState(store)
  const isNoneStarred = board.isStarredOnly && !tasks.some((task) => task.isStarred)
  return (
    <Stack gap={4} {...(columns ? { columns: 3 as const } : {})}>
      {shownOf(board, tasks).map((list) => <ListBlock key={list.id} list={list} board={board} isAddable={columns} />)}
      {isNoneStarred ? <List label={t('cal.tasks.starred')} empty={t('cal.tasks.noStarred')} /> : null}
    </Stack>
  )
}
