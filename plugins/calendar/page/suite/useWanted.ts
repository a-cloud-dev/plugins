import { useEffect, useState } from '@a-cloud/ui'
import { dayNumberOf, zoneTable } from '@/app/engine/time'
import { useTaskState, type CalendarEnv } from '@/app/state/env'
import { hiddenHomeOf } from '@/app/state/hidden'
import { keyOf } from '@/app/state/taskTimes'
import type { ViewAction } from '@/app/state/viewState'
import type { Meeting } from './meetings.ts'

type Wanted = { uid: string; day: number | null }
type Params = { env: CalendarEnv; meetings: readonly Meeting[]; dispatch: (action: ViewAction) => void; onShow: (calendar: string) => void; onTask: (key: string) => void }

export function useWanted({ env, meetings, dispatch, onShow, onTask }: Params): (uid: string, startMs: number | null) => void {
  const [wanted, setWanted] = useState<Wanted | null>(null)
  const { tasks } = useTaskState(env.tasks)
  useEffect(() => {
    if (!wanted) return
    const task = tasks.find(({ uid }) => uid === wanted.uid)
    if (task) {
      setWanted(null)
      return onTask(keyOf(task))
    }
    const isThere = ({ main }: Meeting) => main.source.uid === wanted.uid && (wanted.day === null || (main.startDay <= wanted.day && main.endDay >= wanted.day))
    const found = meetings.find(isThere)?.main
    if (!found) {
      const { events, calendars } = env.store.getState()
      const home = hiddenHomeOf(wanted.uid, events.values(), calendars)
      if (home) onShow(home)
      return
    }
    setWanted(null)
    dispatch({ type: 'select', id: found.id })
    dispatch({ type: 'popover', value: { occurrenceId: found.id, x: 0, y: 0 } })
  }, [wanted, meetings, tasks])
  return (uid, startMs) => {
    const day = startMs === null ? null : dayNumberOf(zoneTable(env.displayZone).instantToLocal(startMs))
    if (day !== null) dispatch({ type: 'goto', day })
    setWanted({ uid, day })
  }
}
