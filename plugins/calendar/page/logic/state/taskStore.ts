import type { Task, TaskSpot, TaskWish } from '@/host/api'
import type { CalendarInfo } from '../engine/model'
import { keyOf } from './taskTimes'
import { placed, subtasksOf } from './taskTree'

export type TaskState = { tasks: readonly Task[]; lists: readonly CalendarInfo[]; loading: 'loading' | 'ready' | 'failed' }

export type Cleared = { gone: string[]; freed: { uid: string; parent: string; etag?: string }[]; more: boolean }
export type Undone = { kept: number }

const AT_ONCE = 180

export type TaskPort = {
  list: () => Promise<Task[]>
  add: (task: Task, wish: TaskWish) => Promise<Task>
  change: (task: Task, wish: TaskWish, moveTo: string | null, etag?: string) => Promise<Task>
  place: (task: Task, spot: TaskSpot, etag?: string) => Promise<Task>
  remove: (task: Task) => Promise<Cleared>
  clear: (calendarId: string) => Promise<Cleared>
  unclear: (calendarId: string, taken: Cleared) => Promise<Undone>
}

function wished(task: Task, { isDone, ...fields }: TaskWish, now: number): Task {
  const doneAt = isDone === undefined ? task.doneAt : isDone ? Math.floor(now / 1000) : null
  return { ...task, ...fields, doneAt }
}

export class TaskStore {
  private state: TaskState
  private readonly listeners = new Set<() => void>()
  private readonly answers = new Map<string, Task>()
  private last: Promise<unknown> = Promise.resolve()
  private open = 0
  private round = 0

  constructor(
    private readonly port: TaskPort,
    known: readonly Task[] | null = null,
    lists: readonly CalendarInfo[] = [],
  ) {
    this.state = { tasks: known ?? [], lists, loading: known ? 'ready' : 'loading' }
  }

  getState = (): TaskState => this.state

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener)
    return () => this.listeners.delete(listener)
  }

  private set(change: Partial<TaskState>): void {
    this.state = { ...this.state, ...change }
    this.listeners.forEach((listener) => listener())
  }

  private put(key: string, task: Task | null): void {
    const { tasks } = this.state
    const isKnown = tasks.some((one) => keyOf(one) === key)
    const left = task === null ? tasks.filter((one) => keyOf(one) !== key) : isKnown ? tasks.map((one) => (keyOf(one) === key ? task : one)) : [...tasks, task]
    this.set({ tasks: left })
  }

  setLists(lists: readonly CalendarInfo[]): void {
    this.set({ lists })
  }

  load = async (): Promise<void> => {
    const round = ++this.round
    try {
      const tasks = await this.port.list()
      if (round === this.round) this.set({ tasks, loading: 'ready' })
    } catch {
      if (round === this.round) this.set({ loading: this.state.loading === 'ready' ? 'ready' : 'failed' })
    }
  }

  private async send<T>(run: () => Promise<T>, heard: (answer: T) => void, takeBack: () => void): Promise<T> {
    this.open += 1
    this.round += 1
    const sent = this.last.then(run, run)
    this.last = sent
    try {
      const answer = await sent
      heard(answer)
      return answer
    } catch (error) {
      takeBack()
      throw error
    } finally {
      this.open -= 1
      if (this.open === 0) this.settle()
    }
  }

  private settle(): void {
    this.answers.forEach((task, key) => this.put(key, task))
    this.answers.clear()
    void this.load()
  }

  add(task: Task, wish: TaskWish): Promise<Task> {
    this.put(keyOf(task), task)
    return this.send(() => this.port.add(task, wish), (answer) => this.answers.set(keyOf(answer), answer), () => this.put(keyOf(task), null))
  }

  change(task: Task, wish: TaskWish, moveTo: string | null = null, etag?: string): Promise<Task> {
    const next = { ...wished(task, wish, Date.now()), calendarId: moveTo ?? task.calendarId }
    if (keyOf(next) !== keyOf(task)) this.put(keyOf(task), null)
    this.put(keyOf(next), next)
    const takeBack = () => {
      this.put(keyOf(next), null)
      this.put(keyOf(task), task)
    }
    return this.send(() => this.port.change(task, wish, moveTo, etag), (answer) => this.answers.set(keyOf(answer), answer), takeBack)
  }

  place(task: Task, spot: TaskSpot, etag?: string): Promise<Task> {
    const before = this.state.tasks
    this.set({ tasks: placed(before, task, spot) })
    return this.send(() => this.port.place(task, spot, etag), (answer) => this.answers.set(keyOf(answer), answer), () => this.set({ tasks: before }))
  }

  async clear(calendarId: string): Promise<Cleared[]> {
    const before = this.state.tasks
    const done = new Set(before.filter((task) => task.calendarId === calendarId && task.doneAt !== null).map((task) => task.uid))
    this.set({ tasks: before.filter((task) => task.calendarId !== calendarId || !done.has(task.uid)).map((task) => (task.calendarId === calendarId && task.parent !== null && done.has(task.parent) ? { ...task, parent: null } : task)) })
    const turns: Cleared[] = []
    const run = async (): Promise<Cleared[]> => {
      do turns.push(await this.port.clear(calendarId))
      while (turns.at(-1)?.more)
      return turns
    }
    return this.send(run, () => undefined, () => this.set({ tasks: before }))
  }

  unclear(calendarId: string, turns: readonly Cleared[]): Promise<number> {
    const run = async () => {
      let kept = 0
      for (const taken of turns) kept += (await this.port.unclear(calendarId, taken)).kept
      return kept
    }
    return this.send(run, () => undefined, () => undefined)
  }

  remove(task: Task): Promise<Cleared[]> {
    const gone = [task, ...subtasksOf(this.state.tasks, task)]
    gone.forEach((one) => this.put(keyOf(one), null))
    const run = async () => {
      const { gone: uids } = await this.port.remove(task)
      return Array.from({ length: Math.ceil(uids.length / AT_ONCE) }, (_, turn) => ({ gone: uids.slice(turn * AT_ONCE, (turn + 1) * AT_ONCE), freed: [], more: false }))
    }
    return this.send(run, () => gone.forEach((one) => this.answers.delete(keyOf(one))), () => gone.forEach((one) => this.put(keyOf(one), one)))
  }
}
