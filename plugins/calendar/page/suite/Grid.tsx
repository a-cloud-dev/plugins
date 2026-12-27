import { Calendar, type ComponentProps } from '@a-cloud/ui'
import { dayOfIso } from '@/engine/time'
import { spanOfInterval } from '@/schedule/items'
import { useEnv } from '@/state/env'
import type { TaskActions } from '@/state/taskActions'
import { signalFor } from '@/ui/palette'
import type { PageActions } from '@/views/pageActions'
import { choose, wholeMenuOf } from './cardMenu.ts'
import type { createCreating } from './creating.ts'
import { NOWHERE } from './creating.ts'
import { EventCard } from './EventCard.tsx'
import type { Opening } from './opening.ts'
import { Quick } from './Quick.tsx'
import type { Beside } from './useBeside.tsx'
import type { EditorState } from './useEditor.ts'
import type { useHourHeight } from './useHourHeight.ts'
import type { Model } from './useModel.ts'
import type { QuickState } from './useQuick.ts'
import type { View } from './useView.ts'
import type { Place } from './views.ts'

type Props = {
  shown: ComponentProps<'Calendar'>
  model: Model
  view: View
  quick: QuickState
  creating: ReturnType<typeof createCreating>
  actions: PageActions
  taskActions: TaskActions
  editor: EditorState
  opening: Opening
  beside: Beside
  hours: ReturnType<typeof useHourHeight>
  isLinked: boolean
  onEnd: (() => void) | null
  onPlace: (place: Place) => void
  onDay: (day: number) => void
}

function InTheCard({ model: { calendars, signals, byKey }, view: { state, dispatch }, quick, creating, opening }: Props) {
  const written = state.quick
  if (written && quick.facts) {
    return <Quick quick={written} calendars={calendars} signals={signals} guests={quick.guests} unclear={quick.unclear} facts={quick.facts} onChange={(change) => dispatch({ type: 'quick', value: { ...written, ...change } })} onSave={creating.save} onMore={creating.more} />
  }
  const opened = state.popover ? byKey.get(state.popover.occurrenceId) : undefined
  return opened ? <EventCard key={opened.main.id} meeting={opened} calendars={calendars} signals={signals} actions={opening.cardOf(opened)} /> : null
}

function useMarks({ model: { calendars, signals, byKey }, view: { state }, quick, editor, beside }: Props) {
  const env = useEnv()
  const { displayZone, prefs } = env
  const drawn = state.quick && quick.facts ? { ...spanOfInterval(quick.facts.interval, displayZone), title: quick.facts.title } : editor.shown
  const home = state.quick?.calendarId ?? editor.written?.draft.calendarId ?? ''
  const selected = (state.popover && byKey.get(state.popover.occurrenceId)?.main.id) ?? state.selectedId
  const chosen = state.selectedId === null ? undefined : byKey.get(state.selectedId)
  return {
    ...(selected ? { selected } : {}),
    ...(drawn ? { draft: { ...drawn, title: drawn.title.slice(0, 500), signal: signals.get(home) ?? signalFor('') } } : {}),
    ...(chosen ? { menu: wholeMenuOf(chosen.main, calendars, signals, env) } : {}),
    ...(beside.interval ? { suggestion: spanOfInterval(beside.interval, displayZone) } : {}),
    newSignal: signals.get(state.quick?.calendarId ?? '') ?? ('blue' as const),
    ...(prefs.secondZone ? { secondTimeZone: prefs.secondZone } : {}),
    workHours: prefs.work.map(({ day, start, end }) => ({ from: start, to: end, weekdays: [day] })),
    weekNumbers: prefs.showWeekNumbers,
  }
}

export function Grid(props: Props) {
  const { shown, model, view: { dispatch }, actions, taskActions, editor, opening, beside, hours, isLinked, onEnd, onPlace, onDay } = props
  const marks = useMarks(props)
  return (
    <Calendar
      {...shown}
      {...marks}
      {...(onEnd ? { onEnd } : {})}
      lanes={beside.lanes}
      sideBySide={beside.isBySide}
      phoneDays={7}
      hourHeight={hours.shown}
      onZoom={hours.show}
      linked={isLinked}
      pager={false}
      onSelect={(id) => dispatch({ type: 'select', id })}
      onOpen={opening.open}
      onCreate={(span) => (editor.written ? editor.place(span) : actions.createAt(span, NOWHERE))}
      onChange={({ id, kind, copy, ...span }) => {
        const task = model.tasks.get(id)
        if (task) taskActions.drop(task, span, { kind, copy })
        else actions.change(id, span, { kind, copy })
      }}
      onDelete={(id) => {
        const occurrence = model.occurrences.get(id)
        if (occurrence) actions.requestDelete(occurrence)
      }}
      onCheck={(id) => {
        const task = model.tasks.get(id)
        if (task) taskActions.toggle(task)
      }}
      onDate={(next) => onDay(dayOfIso(next))}
      onDay={(next) => onPlace({ view: 'day', day: dayOfIso(next) })}
      onMonth={(next) => onPlace({ view: 'month', day: dayOfIso(next) })}
      onEdit={opening.edit}
      onChoose={({ id, item }) => {
        const meeting = model.byKey.get(id)
        if (meeting) choose(item, opening.cardOf(meeting))
      }}
      onClose={opening.close}
    >
      <InTheCard {...props} />
    </Calendar>
  )
}
