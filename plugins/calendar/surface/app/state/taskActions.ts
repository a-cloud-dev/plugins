import type { Task, TaskWish } from '@/host/api'
import type { ScheduleChange, ScheduleSpan } from '@/ui/ScheduleGrid'
import { notify, notifyError } from '@/ui/hooks/snackbar'
import { trashApi } from '../data/trash'
import { canEdit } from '../engine/model'
import type { CalendarEnv } from './env'
import { dueWords } from './taskWords'
import { dueAt, keyOf } from './taskTimes'

const uuid = (): string => crypto.randomUUID()

export function createTaskActions(env: CalendarEnv) {
  const { t, tasks, store, displayZone } = env
  const failed = () => notifyError(t('cal.toast.failed'))
  const mayEdit = (task: Task): boolean => store.getState().calendars.some((calendar) => calendar.id === task.calendarId && canEdit(calendar))

  const change = (task: Task, wish: TaskWish, moveTo: string | null = null) => void tasks.change(task, wish, moveTo).catch(failed)

  const add = (calendarId: string, wish: TaskWish) => {
    const task: Task = { calendarId, uid: uuid(), title: wish.title ?? '', text: wish.text ?? '', due: wish.due ?? null, rules: wish.rules ?? [], doneAt: null }
    void tasks.add(task, wish).catch(failed)
  }

  const finish = (task: Task) => {
    const undo = { label: t('cal.undo'), run: () => change(task, task.rules.length > 0 ? { isDone: false, due: task.due, rules: task.rules } : { isDone: false }) }
    tasks.change(task, { isDone: true }).then((after) => {
      notify(after.doneAt === null && after.due ? t('cal.tasks.next', { when: dueWords(after.due, env) }) : t('cal.tasks.finished'), { action: undo })
    }, failed)
  }

  const restore = async (task: Task) => {
    const { thrown } = await trashApi.page(null)
    const found = thrown.find((one) => one.task !== null && keyOf(one.task) === keyOf(task))
    if (!found) throw new Error('the task is gone')
    await trashApi.restore(found.id)
    await tasks.load()
  }

  const remove = (task: Task) => {
    const undo = { label: t('cal.undo'), run: () => void restore(task).catch(failed) }
    tasks.remove(task).then(() => notify(t('cal.tasks.deleted'), { action: undo }), failed)
  }

  const toggle = (task: Task) => {
    if (!mayEdit(task)) return
    if (task.doneAt === null) finish(task)
    else change(task, { isDone: false })
  }

  const drop = (task: Task, span: ScheduleSpan, { kind, copy }: ScheduleChange) => {
    if (kind === 'resize') return
    const due = span.allDay ? { at: span.start, timeZone: null } : dueAt(Date.parse(span.start), displayZone)
    if (copy) add(task.calendarId, { title: task.title, text: task.text, due, rules: task.rules })
    else change(task, { due })
  }

  return { add, change, remove, toggle, drop, mayEdit }
}

export type TaskActions = ReturnType<typeof createTaskActions>
