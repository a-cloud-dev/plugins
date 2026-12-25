import type { Dispatch } from 'react'
import type { Task } from '@/host/api'
import { clockLocale } from '@/ui/schedule/format'
import { ScheduleGrid } from '@/ui/ScheduleGrid'
import { spanOfInterval } from '@/ui/schedule/items'
import type { Interval } from '@/ui/schedule/machine'
import type { Signal } from '@/ui/theme/signal'
import { isMe } from '../engine/identity'
import { dayOfIso, formatLocalDate } from '../engine/time'
import type { CalendarEnv } from '../state/env'
import { saidAgain } from '../state/proposal'
import { isWholeList } from '../state/range'
import { usualMinutes } from '../state/reminders'
import type { TaskActions } from '../state/taskActions'
import { hourHeightOf, type ViewAction, type ViewState } from '../state/viewState'
import { workingHoursOf } from '../state/work'
import { GridGestures } from './GridGestures'
import type { createActions } from './pageActions'
import { PeopleDay } from './PeopleDay'
import { scheduleLabels, scheduleView } from './schedule'
import type { CalendarModel } from './useCalendarModel'
import { YearView } from './YearView'

type Props = {
  env: CalendarEnv
  isLoaded: boolean
  view: ViewState
  dispatch: Dispatch<ViewAction>
  model: CalendarModel
  actions: ReturnType<typeof createActions>
  taskActions: TaskActions
  draft: Interval | null
  draftTitle: string
  draftColor: Signal
}

export function ViewArea({ env, isLoaded, view, dispatch, model, actions, taskActions, draft, draftTitle, draftColor }: Props) {
  const zone = env.displayZone
  const withTask = (key: string, run: (task: Task) => void): boolean => {
    const task = model.tasks.get(key)
    if (task) run(task)
    return task !== undefined
  }
  if (view.view === 'year') {
    return <YearView anchorDay={view.anchorDay} today={model.today} onGotoDay={(day) => dispatch({ type: 'gotoView', day, view: 'day' })} onGotoMonth={(day) => dispatch({ type: 'gotoView', day, view: 'month' })} />
  }
  if (view.view === 'day' && view.findTime.open && view.findTime.people.length > 0) return <PeopleDay env={env} view={view} model={model} actions={actions} />
  return (
    <GridGestures view={view} dispatch={dispatch} model={model} actions={actions} onCheck={(key) => withTask(key, taskActions.toggle)}>
      <ScheduleGrid
        {...scheduleView(view.view, env.weekStart, env.prefs)}
        {...(view.view === 'agenda' ? { dayCount: view.listDays } : {})}
        listKey={view.visit}
        onListEnd={isLoaded && !isWholeList(view.listDays) ? () => dispatch({ type: 'longerList' }) : undefined}
        date={formatLocalDate(view.anchorDay)}
        entries={model.entries}
        timeZone={zone}
        secondTimeZone={view.secondZone}
        locale={clockLocale(env.locale, env.prefs.clock)}
        labels={{ ...scheduleLabels(env.t), ...(isLoaded ? {} : { empty: '' }) }}
        selectedKey={view.selectedId}
        draft={draft ? { ...spanOfInterval(draft, zone), title: draftTitle, color: draftColor } : null}
        suggestion={model.suggestionInterval ? spanOfInterval(model.suggestionInterval, zone) : null}
        newColor={draftColor}
        lanes={model.lanes}
        workHours={workingHoursOf(env.prefs.work)}
        weekNumbers={env.prefs.showWeekNumbers}
        hourHeight={hourHeightOf(view.hourHeight, env.prefs.compact)}
        slotMinutes={usualMinutes(env.prefs)}
        onSelect={(id) => dispatch({ type: 'select', id })}
        onOpen={(id, at) => (model.tasks.has(id) ? dispatch({ type: 'tasks', value: { open: true, chosen: id } }) : actions.open(id, at))}
        onCreate={actions.createAt}
        onChange={(id, span, change) => withTask(id, (task) => taskActions.drop(task, span, change)) || actions.change(id, span, change)}
        onDelete={(id) => {
          if (withTask(id, taskActions.remove)) return
          const occurrence = model.occurrenceMap.get(id)
          if (occurrence && model.editableCalendars.has(occurrence.calendarId)) actions.requestDelete(occurrence)
        }}
        onDate={(date) => dispatch({ type: 'goto', day: dayOfIso(date) })}
        onOpenDay={(date) => dispatch({ type: 'gotoView', day: dayOfIso(date), view: 'day' })}
        onAction={(id, action) => {
          if (withTask(id, taskActions.toggle)) return
          const occurrence = model.occurrenceMap.get(id)
          if (occurrence) actions.rsvp(occurrence, saidAgain(action === 'accepted' ? 'accepted' : 'declined', occurrence, (email) => isMe(env.myAddresses, email)))
        }}
      />
    </GridGestures>
  )
}
