import { createContext, useContext, useSyncExternalStore } from 'react'
import type { Locale } from '@/host/i18n'
import type { Formatter } from '@/ui/schedule/format'
import type { BusyInterval, Person } from '../engine/model'
import type { CalendarTranslator } from '../messages'
import type { CalendarPrefs } from './prefs'
import type { CalendarStore, StoreState } from './store'
import type { TaskState, TaskStore } from './taskStore'

export type CalendarEnv = {
  store: CalendarStore
  tasks: TaskStore
  displayZone: string
  myAddresses: readonly string[]
  myMail: string | null
  people: readonly Person[]
  busy: ReadonlyMap<string, readonly BusyInterval[]>
  weekStart: number
  locale: Locale
  t: CalendarTranslator
  fmt: Formatter
  now: number
  prefs: CalendarPrefs
  reload: () => void
}

export const CalendarEnvContext = createContext<CalendarEnv | null>(null)

export function useEnv(): CalendarEnv {
  const env = useContext(CalendarEnvContext)
  if (!env) throw new Error('CalendarEnvContext is missing')
  return env
}

export function useStoreState(store: CalendarStore): StoreState {
  return useSyncExternalStore(store.subscribe, store.getState, store.getState)
}

export function useTaskState(tasks: TaskStore): TaskState {
  return useSyncExternalStore(tasks.subscribe, tasks.getState, tasks.getState)
}
