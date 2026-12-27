import type { CalendarInfo } from '@/engine/model'
import type { Occurrence } from '@/engine/occurrence'
import { reasonOf, termsOf } from '@/engine/matching'
import { useTaskState, type CalendarEnv } from '@/state/env'
import { keyOf as taskKeyOf, tasksAbout } from '@/state/taskTimes'
import { dueWords } from '@/state/taskWords'
import { useFound } from '@/state/useFound'
import type { Task } from '@/host/api'
import { keyOf } from './entries.ts'
import { meetingsOf } from './meetings.ts'

const MOST_TASKS = 20
const MOST_OFFERED = 6
const LONGEST = 500

export type Hits = { text: string; isRead: boolean; events: readonly Occurrence[]; tasks: readonly Task[] }

export const saidOf = (parts: readonly string[]): string => parts.filter(Boolean).join(' · ').slice(0, LONGEST)

export function whenOf(hit: Occurrence, { fmt }: Pick<CalendarEnv, 'fmt'>): string {
  return hit.allDay ? fmt.dayMedium(hit.startDay) : `${fmt.dayMedium(hit.startDay)}, ${fmt.time(hit.startMs)}`
}

export function useHits(env: CalendarEnv, calendars: readonly CalendarInfo[], text: string): Hits {
  const { tasks } = useTaskState(env.tasks)
  const found = useFound(text, env)
  const homes = new Map(calendars.map((calendar) => [calendar.id, calendar]))
  return {
    text,
    isRead: found?.text === text,
    events: meetingsOf(found?.hits ?? [], homes).map(({ main }) => main),
    tasks: found === null ? [] : tasksAbout(tasks, text, env.displayZone, env.now).slice(0, MOST_TASKS),
  }
}

export type Offered = ReturnType<typeof offeredFrom>

export function offeredFrom({ text, events, tasks }: Hits, env: CalendarEnv, { onEvent, onTask }: { onEvent: (hit: Occurrence) => void; onTask: (key: string) => void }) {
  const terms = termsOf(text)
  const nameOf = (title: string) => title || env.t('cal.noTitle')
  const found = [
    ...events.map((hit) => ({ id: keyOf(`hit:${hit.id}`), icon: 'calendar' as const, label: saidOf([nameOf(hit.title), whenOf(hit, env), hit.location, reasonOf(hit.fields, terms) ?? '']), run: () => onEvent(hit) })),
    ...tasks.map((task) => ({ id: keyOf(`hit:${taskKeyOf(task)}`), icon: 'check' as const, label: saidOf([nameOf(task.title), env.t('cal.tasks.name'), task.due ? dueWords(task.due, env) : '']), run: () => onTask(taskKeyOf(task)) })),
  ]
  return found.slice(0, MOST_OFFERED)
}
