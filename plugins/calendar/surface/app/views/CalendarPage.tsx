import { useEffect, useReducer, useRef, useState } from 'react'
import { PlusIcon } from 'lucide-react'
import type { CalendarSettings, Place } from '@/host/api'
import { useLocale } from '@/host/i18n'
import { hear, tell } from '@/host/link'
import { Button } from '@/ui/Button'
import { notifyError } from '@/ui/hooks/snackbar'
import { useCovered } from '@/ui/hooks/useCovered'
import { useIsPhone, useIsSmall, useIsTablet } from '@/ui/hooks/useMediaQuery'
import { useMinuteClock } from '@/ui/hooks/useMinuteClock'
import { clockLocale, makeFormatter } from '@/ui/schedule/format'
import { calendarsApi } from '../data/calendars'
import { useNamedGuests } from '../data/useNamedGuests'
import type { BusyInterval, Person } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { dayNumberOf, MS_DAY, MS_MINUTE, ymdOfDay, zoneTable } from '../engine/time'
import { calendarTranslator } from '../messages'
import * as parser from '../nlp/parse'
import { CalendarEnvContext, type CalendarEnv } from '../state/env'
import { hiddenHomeOf } from '../state/hidden'
import type { EditorDraft } from '../state/editorDraft'
import type { Loading } from '../state/loading'
import type { CalendarPrefs } from '../state/prefs'
import { isGridView, LOADED_MARGIN_DAYS, stepAnchor, type ViewKind } from '../state/range'
import { usualMinutes } from '../state/reminders'
import type { CalendarStore } from '../state/store'
import { createTaskActions } from '../state/taskActions'
import type { TaskStore } from '../state/taskStore'
import { initialViewState, reduceView } from '../state/viewState'
import { CalendarManager } from '../ui/CalendarManager'
import { FIND_WINDOW_MS, FindTimePanel } from '../ui/FindTimePanel'
import { GoToDate } from '../ui/GoToDate'
import { LoadNotice } from '../ui/LoadNotice'
import { DEFAULT_COLOR, signalFor } from '../ui/palette'
import { SearchResults } from '../ui/SearchResults'
import { SettingsDialog } from '../ui/SettingsDialog'
import { Sidebar } from '../ui/Sidebar'
import { TasksPanel } from '../ui/TasksPanel'
import { Welcome } from '../ui/Welcome'
import { createActions, derivedInterval, writableCalendar } from './pageActions'
import { PageDialogs } from './PageDialogs'
import { SideColumn } from './SideColumn'
import { useCalendarModel } from './useCalendarModel'
import { useCommands } from './useCommands'
import { useEditorTold } from './useEditorTold'
import { useDeepLink } from './useDeepLink'
import { usePageKeys } from './usePageKeys'
import { useSwipe } from './useSwipe'
import { ViewArea } from './ViewArea'

export type CalendarPageProps = {
  store: CalendarStore
  tasks: TaskStore
  displayZone: string
  myAddresses: readonly string[]
  myMail: string | null
  people: readonly Person[]
  busy: ReadonlyMap<string, readonly BusyInterval[]>
  onSearchPeople: (query: string) => void
  onBusy: (ids: string[], fromMs: number, toMs: number) => void
  onRange: (range: { fromMs: number; toMs: number }) => void
  initialView: ViewKind
  path: string
  place: Place | null
  draft: EditorDraft | null
  isNew: boolean
  settings: CalendarSettings
  prefs: CalendarPrefs
  loading: Loading
  reloadKey: number
  onReload: () => void
  onSettings: (settings: CalendarSettings) => void
}

const HALF_HOUR_MS = 30 * MS_MINUTE
const ZONES = Intl.supportedValuesOf('timeZone')

function useEnvOf(props: CalendarPageProps): CalendarEnv {
  const locale = useLocale()
  const now = useMinuteClock()
  const { store, tasks, displayZone, myAddresses, myMail, people, busy, prefs } = props
  return { store, tasks, displayZone, myAddresses, myMail, people, busy, prefs, weekStart: props.settings.weekStart, locale, t: calendarTranslator(locale), fmt: makeFormatter(clockLocale(locale, prefs.clock), displayZone), now, reload: props.onReload }
}

export function CalendarPage(props: CalendarPageProps) {
  const env = useEnvOf(props)
  const { store, displayZone, place, onRange, onBusy } = props
  const { fmt, now, t } = env
  const phone = useIsPhone()
  const small = useIsSmall()
  const compact = useIsTablet()
  const table = zoneTable(displayZone)
  const nowLocal = table.instantToLocal(now)
  const [view, dispatch] = useReducer(reduceView, undefined, () => initialViewState(place?.day ?? dayNumberOf(nowLocal), place?.view ?? props.initialView, props.settings.secondZone))
  const [settingsOpen, setSettingsOpen] = useState(false)
  const [gotoOpen, setGotoOpen] = useState(false)
  const [sideOpen, setSideOpen] = useState(!compact && (place?.isSideOpen ?? true))
  const [isAdding, setAdding] = useState(false)
  const model = useCalendarModel(env, view)
  const { fromDay, toDay } = model.range
  const isYear = view.view === 'year'
  useEffect(() => {
    if (isYear) return
    onRange({ fromMs: table.localToInstant((fromDay - LOADED_MARGIN_DAYS) * MS_DAY), toMs: table.localToInstant((toDay + LOADED_MARGIN_DAYS) * MS_DAY) })
  }, [fromDay, toDay, isYear, displayZone, props.reloadKey])
  const asked = view.findTime.people.join(',')
  useEffect(() => {
    const from = Math.floor(now / MS_DAY) * MS_DAY
    if (view.findTime.open) onBusy(view.findTime.people, from, from + FIND_WINDOW_MS + MS_DAY)
  }, [view.findTime.open, asked])
  const mainRef = useRef<HTMLDivElement>(null)
  const centre = () => {
    const rect = mainRef.current?.getBoundingClientRect()
    return { x: (rect?.left ?? 0) + Math.max(16, (rect?.width ?? 600) / 2 - 224), y: (rect?.top ?? 0) + 120 }
  }
  const parse = (text: string) => parser.parseQuick(text, nowLocal, env.locale)
  const parsedQuick = view.quick?.title ? parse(view.quick.title) : null
  const named = useNamedGuests(parsedQuick?.participants ?? [])
  const actions = createActions({ env, view, dispatch, occurrences: model.occurrenceMap, parse, nowLocal, named: named.guests })
  const taskActions = createTaskActions(env)
  const showTasks = (chosen: string | null = null) => dispatch({ type: 'tasks', value: { open: true, chosen } })
  const hideTasks = () => dispatch({ type: 'tasks', value: { open: false, chosen: null } })
  usePageKeys({ env, view, dispatch, model, actions, onCreate: () => create(), onAddCalendar: () => setAdding(true), onGoto: () => setGotoOpen(true), onSettings: () => setSettingsOpen(true), onTasks: () => showTasks() })
  const quickInterval = view.quick ? derivedInterval(view.quick, parsedQuick) : null
  const quickColor = signalFor(model.colors.get(view.quick?.calendarId ?? '') ?? DEFAULT_COLOR)
  const create = (title = '') => {
    const start = Math.ceil((now + MS_MINUTE) / HALF_HOUR_MS) * HALF_HOUR_MS
    const day = isGridView(view.view) ? (model.days.includes(model.today) ? model.today : (model.days[0] ?? model.today)) : view.anchorDay
    const minute = day === model.today ? Math.round(table.instantToLocal(start) / MS_MINUTE) : day * 1440 + 9 * 60
    actions.openQuick({ start: minute, end: minute + usualMinutes(env.prefs), allDay: false }, centre(), [], title)
  }
  const step = (direction: 1 | -1) => dispatch({ type: 'goto', day: stepAnchor(view.view, view.anchorDay, direction) })
  useCommands({
    create: () => create(),
    today: () => dispatch({ type: 'goto', day: model.today }),
    previous: () => step(-1),
    next: () => step(1),
    goto: () => setGotoOpen(true),
    side: () => setSideOpen(!sideOpen),
    undo: () => void store.undo(),
    redo: () => void store.redo(),
    findTime: () => dispatch({ type: 'findTime', value: { open: true, picked: null } }),
    calendar: () => setAdding(true),
    settings: () => setSettingsOpen(true),
    print: () => dispatch({ type: 'printing', value: true }),
    shortcuts: () => dispatch({ type: 'shortcuts', value: true }),
    trash: () => dispatch({ type: 'trash', value: true }),
    tasks: () => showTasks(),
  }, (next) => dispatch({ type: 'view', view: next }))
  useEditorTold({ view, dispatch, state: model.state, draft: props.draft })
  const swiping = useSwipe(compact && view.view !== 'agenda', step)
  const isRound = !useCovered() && small && !view.tasks.open
  const reveal = (uid: string) => {
    const home = hiddenHomeOf(uid, model.state.events.values(), model.state.calendars)
    if (home) toggle(home, true)
  }
  const openLink = useDeepLink({ path: props.path, zone: displayZone, occurrences: model.occurrences, tasks: model.tasks, dispatch, centre, create, reveal, side: () => setSideOpen(true), settings: () => setSettingsOpen(true), findTime: () => dispatch({ type: 'findTime', value: { open: true, picked: null } }) })
  const find = (found: Occurrence) => openLink(found.source.uid, found.startDay)
  const toggle = (id: string, visible: boolean) => {
    store.setCalendarVisible(id, visible)
    calendarsApi.show(id, visible).catch(() => notifyError(t('cal.toast.failed')))
  }
  const goto = (day: number) => {
    if (compact) setSideOpen(false)
    dispatch({ type: 'goto', day })
  }
  const popover = view.popover ? model.occurrenceMap.get(view.popover.occurrenceId) ?? null : null
  const editing = view.editor?.occurrenceId ? model.occurrenceMap.get(view.editor.occurrenceId) : undefined
  const { anchorDay } = view
  const title = view.view === 'year' ? String(ymdOfDay(anchorDay).year) : phone ? fmt.monthLong(anchorDay) : view.view === 'day' ? fmt.dayLong(anchorDay) : view.view === 'month' || view.view === 'agenda' ? fmt.monthYear(anchorDay) : fmt.rangeTitle(fromDay, toDay - 1)
  const home = props.isNew && props.loading === 'ready' ? model.state.calendars.find((calendar) => calendar.isDefault)?.id : undefined
  const canUndo = model.state.undoStack.length > 0
  const canRedo = model.state.redoStack.length > 0
  useEffect(() => hear('notMade', () => notifyError(t('cal.export.failed'))), [t])
  useEffect(() => tell('shown', { title, day: anchorDay, view: view.view, canUndo, canRedo, isSideOpen: sideOpen, isRound }), [title, anchorDay, view.view, canUndo, canRedo, sideOpen, isRound])
  const pickSuggestion = (index: number) => {
    dispatch({ type: 'findTime', value: { picked: index } })
    const suggestion = model.suggestions[index]
    if (!suggestion) return
    const day = dayNumberOf(table.instantToLocal(suggestion.startMs))
    if (!model.days.includes(day)) dispatch({ type: 'goto', day })
  }
  return (
    <CalendarEnvContext.Provider value={env}>
      <div data-slot="calendar" className="flex h-full flex-col overflow-hidden bg-background text-foreground">
        {isYear ? null : <LoadNotice state={props.loading} onRetry={props.onReload} />}
        {gotoOpen ? <GoToDate day={anchorDay} onGo={goto} onClose={() => setGotoOpen(false)} /> : null}
        {isAdding ? <CalendarManager target={{ kind: 'create' }} onClose={() => setAdding(false)} /> : null}
        {settingsOpen ? (
          <SettingsDialog
            settings={props.settings}
            zones={ZONES}
            onSaved={(saved) => {
              props.onSettings(saved)
              dispatch({ type: 'secondZone', value: saved.secondZone })
            }}
            onClose={() => setSettingsOpen(false)}
          />
        ) : null}
        <div className="flex min-h-0 flex-1">
          <SideColumn open={sideOpen} floating={compact} label={t('cal.myCalendars')} onClose={() => setSideOpen(false)}>
            <Sidebar
              calendars={model.state.calendars}
              anchorDay={anchorDay}
              today={model.today}
              findTimeOpen={view.findTime.open}
              onFindTime={() => {
                if (compact) setSideOpen(false)
                dispatch({ type: 'findTime', value: { open: !view.findTime.open, picked: null } })
              }}
              tasksOpen={view.tasks.open}
              onTasks={() => {
                if (compact) setSideOpen(false)
                if (view.tasks.open) hideTasks()
                else showTasks()
              }}
              onTrash={() => {
                if (compact) setSideOpen(false)
                dispatch({ type: 'trash', value: true })
              }}
              onCreate={compact ? undefined : () => create()}
              onPick={goto}
              onMonth={(day) => dispatch({ type: 'goto', day })}
              onToggle={toggle}
            />
          </SideColumn>
          <main ref={mainRef} {...swiping} className="relative flex min-w-0 flex-1 flex-col overflow-hidden outline-none" tabIndex={-1}>
            {home && model.state.events.size === 0 ? <Welcome home={home} /> : null}
            <ViewArea env={env} isLoaded={props.loading === 'ready'} view={view} dispatch={dispatch} model={model} actions={actions} taskActions={taskActions} draft={quickInterval} draftTitle={parsedQuick?.title || view.quick?.title || ''} draftColor={quickColor} />
            <SearchResults place={`${view.view}:${view.visit}`} onPick={find} onTask={showTasks} />
            {(compact || !sideOpen) && !small && !view.quick ? (
              <div className="absolute right-4 bottom-4 z-10">
                <Button variant="filled" large icon={PlusIcon} onClick={() => create()}>{t('cal.create')}</Button>
              </div>
            ) : null}
          </main>
          {view.tasks.open ? <TasksPanel calendars={model.state.calendars} chosen={view.tasks.chosen} home={writableCalendar(env)} actions={taskActions} parse={(text) => parser.parseQuick(text, nowLocal, env.locale, true)} onChoose={showTasks} onClose={hideTasks} /> : null}
          {view.findTime.open ? (
            <FindTimePanel
              directory={props.people}
              onSearch={props.onSearchPeople}
              selected={view.findTime.people}
              duration={view.findTime.duration}
              relax={view.findTime.relax}
              suggestions={model.suggestions}
              picked={view.findTime.picked}
              onPeople={(people) => dispatch({ type: 'findTime', value: { people, picked: null } })}
              onDuration={(duration) => dispatch({ type: 'findTime', value: { duration, picked: null } })}
              onRelax={(relax) => dispatch({ type: 'findTime', value: { relax, picked: null } })}
              onPick={pickSuggestion}
              onCreate={() => model.suggestionInterval && actions.openQuick(model.suggestionInterval, centre(), view.findTime.people)}
              onClose={() => dispatch({ type: 'findTime', value: { open: false, picked: null } })}
            />
          ) : null}
        </div>
        <PageDialogs view={view} dispatch={dispatch} model={model} actions={actions} parsedQuick={parsedQuick} named={named} quickInterval={quickInterval} editing={editing} popover={popover} onShow={(id) => toggle(id, true)} />
        <div className="sr-only" role="status" aria-live="polite">{view.announcement}</div>
        <div className="sr-only" aria-live="polite">{title}</div>
      </div>
    </CalendarEnvContext.Provider>
  )
}
