import type { Task, TaskSpot, TaskWish } from '@/host/api'
import type { ScheduleChange, ScheduleSpan } from '@/schedule/types'
import { Refusal } from '@/host/link'
import { notify, notifyError } from '@/host/notices'
import { canEdit } from '../engine/model'
import type { CalendarEnv } from './env'
import type { Cleared } from './taskStore'
import { dueWords } from './taskWords'
import { spotOfNow, subtasksOf } from './taskTree'
import { dueAt, keyOf } from './taskTimes'
import { uuid } from './uuid'

const CHANGED = 'somebody changed the task'

export function createTaskActions(env: CalendarEnv) {
  const { t, tasks, store, displayZone } = env
  const failed = () => notifyError(t('cal.toast.failed'))
  const undone = (error: unknown) => notifyError(t(error instanceof Refusal && error.reason === CHANGED ? 'cal.tasks.stale' : 'cal.toast.failed'))
  const failedOnce = (again: () => void) => () => notify(t('cal.toast.failed'), { tone: 'error', action: { label: t('cal.load.retry'), run: again } })
  const mayEdit = (task: Task): boolean => [...store.getState().calendars, ...tasks.getState().lists].some((calendar) => calendar.id === task.calendarId && canEdit(calendar))

  const change = (task: Task, wish: TaskWish, moveTo: string | null = null): void => void tasks.change(task, wish, moveTo).catch(failedOnce(() => change(task, wish, moveTo)))

  const add = (calendarId: string, wish: TaskWish, parent: string | null = null): void => {
    const held = tasks.getState().tasks.filter((task) => task.calendarId === calendarId && task.parent === parent)
    const orders = held.map((task) => task.order)
    const next = parent === null ? Math.min(...orders) - 1 : Math.max(...orders) + 1
    const order = orders.length === 0 ? -Math.floor(env.now / 1000) : next
    const task: Task = { calendarId, uid: uuid(), title: wish.title ?? '', text: wish.text ?? '', due: wish.due ?? null, rules: wish.rules ?? [], doneAt: null, isStarred: false, order, parent }
    void tasks.add(task, wish).catch(failedOnce(() => add(calendarId, wish, parent)))
    notify(wish.due ? t('cal.announce.created', { title: task.title, when: dueWords(wish.due, env) }) : t('cal.tasks.added', { title: task.title }))
  }

  const reopening = (task: Task): TaskWish => (task.rules.length > 0 ? { isDone: false, due: task.due, rules: task.rules } : { isDone: false })
  const reopen = (task: Task) => change(task, reopening(task))

  const finish = (task: Task) => {
    const below = subtasksOf(tasks.getState().tasks, task).filter((one) => one.doneAt === null)
    tasks.change(task, { isDone: true }).then((after) => {
      const reopenBelow = () => {
        below.forEach((one) => {
          const etag = after.followed?.find(({ uid }) => uid === one.uid)?.etag
          if (etag) void tasks.change(one, reopening(one), null, etag).catch(undone)
        })
      }
      const run = () => void tasks.change(task, reopening(task), null, after.etag).then(reopenBelow, undone)
      const undo = { label: t('cal.undo'), run }
      notify(after.doneAt === null && after.due ? t('cal.tasks.next', { when: dueWords(after.due, env) }) : t('cal.tasks.finished'), { action: undo })
    }, failed)
  }

  const undoable = (calendarId: string, turns: readonly Cleared[], said: string) => {
    const run = () => void tasks.unclear(calendarId, turns.toReversed()).then((kept) => kept > 0 && notify(t('cal.tasks.kept')), failed)
    notify(said, { action: { label: t('cal.undo'), run } })
  }

  const remove = (task: Task) => {
    tasks.remove(task).then((turns) => undoable(task.calendarId, turns, t('cal.tasks.deleted')), failed)
  }

  const clearDone = (calendarId: string) => {
    tasks.clear(calendarId).then((turns) => undoable(calendarId, turns, t('cal.tasks.cleared')), failed)
  }

  const place = (task: Task, spot: TaskSpot, listName: string | null = null): void => {
    const back = spotOfNow(tasks.getState().tasks, task)
    tasks.place(task, spot).then((after) => {
      const run = () => void tasks.place(after, back, after.etag).catch(undone)
      if (listName !== null) notify(t('cal.tasks.moved', { list: listName }), { action: { label: t('cal.undo'), run } })
    }, failed)
  }

  const star = (task: Task) => change(task, { isStarred: !task.isStarred })

  const toggle = (task: Task) => {
    if (!mayEdit(task)) return
    if (task.doneAt === null) finish(task)
    else change(task, { isDone: false })
  }

  const drop = (task: Task, span: ScheduleSpan, { kind, copy }: ScheduleChange) => {
    if (kind === 'resize') return
    const due = span.allDay ? { at: span.start, timeZone: null } : dueAt(Date.parse(span.start), displayZone)
    if (copy) add(task.calendarId, { title: task.title, text: task.text, due, rules: task.rules })
    else {
      tasks.change(task, { due }).then((after) => {
        const run = () => void tasks.change(after, { due: task.due }, null, after.etag).catch(undone)
        notify(t('cal.announce.moved', { title: task.title || t('cal.noTitle'), when: dueWords(due, env) }), { action: { label: t('cal.undo'), run } })
      }, failed)
    }
  }

  return { add, change, clearDone, place, star, remove, toggle, drop, mayEdit }
}

export type TaskActions = ReturnType<typeof createTaskActions>
