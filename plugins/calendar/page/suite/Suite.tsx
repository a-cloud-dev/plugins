import { Calendar, Page, Toast, useNarrow, useReducer, useState, useT, useVisit } from '@a-cloud/ui'
import { calendarsApi } from '@/data/calendars'
import type { Link } from '@/engine/model'
import { dayNumberOf, dayOfIso, formatLocalDate, MS_MINUTE, zoneTable } from '@/engine/time'
import type { Occurrence } from '@/engine/occurrence'
import { copyOf, draftFromOccurrence, homeFor } from '@/state/editorDraft'
import { CalendarEnvContext, useStoreState } from '@/state/env'
import { mayChange } from '@/state/forward'
import { usualMinutes } from '@/state/reminders'
import { keyOf as taskKeyOf } from '@/state/taskTimes'
import { createTaskActions } from '@/state/taskActions'
import { initialViewState, reduceView } from '@/state/viewState'
import { createActions } from '@/views/pageActions'
import { signalFor } from '@/ui/palette'
import { fileKey } from '@/ui/links'
import { spanOfInterval } from '@/schedule/items'
import { COMMANDS } from '../commands.ts'
import { DueNotices, useDue } from './Due.tsx'
import type { CalendarProps, SuiteState } from './env.ts'
import { Editor } from './Editor.tsx'
import { EventCard, type CardActions } from './EventCard.tsx'
import { Head, Keys } from './Head.tsx'
import { followed } from './followed.ts'
import { createCalendarActions, createCardActions } from './doings.ts'
import { useAsked } from './useAsked.ts'
import { useBeside, PANELS } from './useBeside.tsx'
import { useHourHeight } from './useHourHeight.ts'
import { useKeptEvents } from './kept.ts'
import { besideEachOther } from './entries.ts'
import type { Meeting } from './meetings.ts'
import { ManagingDialog, type Managing } from './Managing.tsx'
import { Exported, Notes } from './Notes.tsx'
import { choose, wholeMenuOf } from './cardMenu.ts'
import { Paper } from './Paper.tsx'
import { Overlay, type Shown } from './Overlay.tsx'
import { Questions } from './Questions.tsx'
import { Quick } from './Quick.tsx'
import { SideBar } from './SideBar.tsx'
import { useEditor } from './useEditor.ts'
import { spanOf, useModel } from './useModel.ts'
import { useList } from './useList.ts'
import { useNotices } from './useNotices.ts'
import { useQuick } from './useQuick.ts'
import { useWanted } from './useWanted.ts'
import { useYear } from './useYear.ts'
import { daysOf, kitView, PHONE_CHOICES, PHONE_VIEWS, rangeOf, stepOf, titleOf, type ShownView } from './views.ts'

const HALF_HOUR_MS = 30 * MS_MINUTE
const MORNING = 9 * 60
const NOWHERE = { x: 0, y: 0 }

export type Place = { view: ShownView; day: number }
type Props = { page: CalendarProps; suite: SuiteState; place: Place; onPlace: (place: Place) => void }

export function Suite({ page, suite, place, onPlace }: Props) {
  const { env, told, tell, isUnsaved } = suite
  const { store, displayZone, now, prefs, weekStart } = env
  const t = useT()
  const visit = useVisit()
  const [isFileWaiting, setFileWaiting] = useState(page.exported)
  const giveFile = async (address: string) => {
    const errors = await visit('get', address, undefined, { download: 'export' })
    if (errors.download === 'late') setFileWaiting(true)
    else if (Object.keys(errors).length > 0) tell(env.t('cal.export.failed'))
  }
  const isNarrow = useNarrow()
  const [held, dispatch] = useReducer(reduceView, undefined, () => initialViewState(place.day, 'week'))
  const state = followed(held, store.idNow)
  const { day } = place
  const list = useList(day)
  const range = rangeOf(place.view, day, weekStart, list.days)
  const model = useModel(env, range)
  const { loading, retry } = useKeptEvents(store, page.drawn, spanOf(range, displayZone), page.seen, () => {
    void env.tasks.load()
    void calendarsApi.list().then((calendars) => store.setCalendars(calendars), () => undefined)
  })
  const { undoStack, redoStack } = useStoreState(store)
  const [isAdding, setAdding] = useState(false)
  const [isGreeted, setGreeted] = useState(false)
  const isEmpty = page.me.isNew && !isGreeted && undoStack.length === 0 && loading === 'ready' && model.meetings.length === 0
  const hours = useHourHeight(prefs, () => tell(env.t('cal.toast.failed')))
  const { reload, reread, show } = createCalendarActions({ env, tell, retry })
  const quick = useQuick(env, state)
  const actions = createActions({ env, view: state, dispatch, occurrences: model.occurrences, parse: quick.parse, nowLocal: zoneTable(displayZone).instantToLocal(now), named: quick.named })
  const taskActions = createTaskActions(env)
  const today = dayNumberOf(zoneTable(displayZone).instantToLocal(now))
  const goto = (next: number) => onPlace({ view: place.view, day: next })
  const put = (action: Parameters<typeof dispatch>[0]) => {
    if (action.type === 'goto') goto(action.day)
    if (action.type === 'reopen') goto(action.place.anchorDay)
    dispatch(action)
  }
  const editor = useEditor({ env, state, dispatch: put, model, range, day })
  const { written, words } = editor
  const due = useDue(env)
  const beside = useBeside({ env, model, range, day, editor, taskActions, tell, goto, onExport: () => void giveFile('/export'), onPick: ({ source, startMs }) => wish(source.uid, startMs) })
  const wish = useWanted({ env, meetings: model.meetings, dispatch: put, onShow: (id) => show(id, true), onTask: (key) => beside.showTask(key) })
  const { hold } = useNotices({ isCardOpen: state.popover !== null, env, range, seen: new Set(model.meetings.map(({ main }) => main.source.uid)), tell, onShow: (id) => show(id, true), dispatch, words, showEvent: wish })
  const { isBySide } = beside
  const view = isBySide ? 'day' : place.view
  const counts = useYear(env, view === 'year' ? day : null, () => tell(env.t('cal.load.failed')))
  const [isPrinting, setPrinting] = useState(false)
  const [managing, setManaging] = useState<Managing | null>(null)
  const [overlay, setOverlay] = useState<Shown | null>(null)

  const create = (title = '') => {
    const days = daysOf(view, day, weekStart)
    const at = days.length === 0 ? day : days.includes(today) ? today : (days[0] ?? today)
    const soon = Math.round(zoneTable(displayZone).instantToLocal(Math.ceil((now + MS_MINUTE) / HALF_HOUR_MS) * HALF_HOUR_MS) / MS_MINUTE)
    const start = at === today ? soon : at * 1440 + MORNING
    actions.openQuick({ start, end: start + usualMinutes(prefs), allDay: false }, NOWHERE, [], title)
  }
  const changeView = (next: string) => {
    const known = [...PHONE_CHOICES, '4days', 'workweek'] as const
    const chosen = known.find((one) => one === next)
    if (!chosen) return
    beside.putBySide(chosen === 'day')
    onPlace({ view: chosen, day })
    const phoneView = PHONE_VIEWS.find((one) => one === chosen)
    if (isNarrow && phoneView) prefs.update({ phoneView }).catch(() => undefined)
  }
  const goToday = () => {
    list.fromTop()
    goto(today)
  }
  const commands = { today: goToday, previous: () => goto(stepOf(view, day, -1)), next: () => goto(stepOf(view, day, 1)), undo: () => store.undo(), redo: () => store.redo(), reload: retry, edit: () => editSelected(), view: changeView }
  const editSelected = () => editEntry(state.popover?.occurrenceId ?? state.selectedId ?? '')
  const editEntry = (id: string) => {
    const chosen = model.occurrences.get(id)
    if (chosen && mayChange(chosen) && model.calendars.some(({ id, rights }) => id === chosen.calendarId && rights.mayWriteAll)) editor.open(draftFromOccurrence(chosen, displayZone))
  }
  const run = (asking: string) => {
    const panel = PANELS.find((one) => one === asking)
    if (panel) return beside.toggle(panel)
    if (asking === 'calendar') return setManaging({ what: 'create', calendar: null })
    if (asking === 'goto') return setOverlay({ kind: asking })
    if (asking === 'print') setPrinting(true)
  }
  const { asked } = page
  useAsked(asked, { create, run, changeView, wish, goto: (at) => goto(dayNumberOf(zoneTable(displayZone).instantToLocal(at))) })
  const command = (id: string) => (id === 'create' ? create() : id === 'today' ? commands.today() : run(id))
  const giveLink = ({ href }: Link, event: string | null) => void giveFile(`/files/${encodeURIComponent(fileKey(href) ?? '')}${event ? `?event=${encodeURIComponent(event)}` : ''}`)
  const close = () => {
    dispatch({ type: 'popover', value: null })
    dispatch({ type: 'quick', value: null })
  }
  const passOver = (kind: 'forward' | 'write', occurrence: Occurrence) => {
    close()
    setOverlay({ kind, occurrence })
  }
  const copy = (occurrence: Occurrence) => editor.open(copyOf(occurrence, displayZone, homeFor(model.calendars, occurrence.calendarId), env.myAddresses))
  const closeEdited = ({ eventId }: Occurrence) => written?.occurrence?.eventId === eventId && editor.close()
  const removeEdited = (occurrence: Occurrence) => {
    actions.requestDelete(occurrence)
    if (occurrence.source.recurrenceRules.length === 0 || occurrence.recurrenceId === null) editor.close()
  }
  const cardActions = ({ main }: Meeting): CardActions => ({
    ...createCardActions({ occurrence: main, env, editor, actions }),
    forward: () => passOver('forward', main),
    write: () => passOver('write', main),
    file: (link) => giveLink(link, main.eventId),
    close,
  })
  const save = () => {
    const written = state.quick
    actions.saveQuick()
    hold(written)
  }
  const more = () => {
    const full = quick.full()
    dispatch({ type: 'quick', value: null })
    if (full) editor.open(full)
  }
  const opened = state.popover ? model.byKey.get(state.popover.occurrenceId) : undefined
  const drawn = state.quick && quick.facts ? { ...spanOfInterval(quick.facts.interval, displayZone), title: quick.facts.title } : editor.shown
  const home = state.quick?.calendarId ?? written?.draft.calendarId ?? ''
  const draft = drawn ? { ...drawn, title: drawn.title.slice(0, 500), signal: model.signals.get(home) ?? signalFor('') } : undefined
  const selected = opened?.main.id ?? state.selectedId
  const open = (id: string) => {
    const task = model.tasks.get(id)
    if (task) beside.showTask(taskKeyOf(task))
    else actions.open(id, NOWHERE)
  }
  const shown = {
    label: t('cal.title'),
    ...kitView(view, weekStart, prefs.showWeekends, list.days),
    date: formatLocalDate(day),
    entries: view === 'year' ? [] : isBySide ? besideEachOther(model.entries, model.byKey, model.calendars) : model.entries,
    counts,
    timeZone: displayZone,
    clock: prefs.clock,
  }
  const chosen = state.selectedId === null ? undefined : model.byKey.get(state.selectedId)
  return (
    <CalendarEnvContext.Provider value={env}>
      <Page
        title={titleOf(view, day, range, isNarrow, env)}
        tabTitle={due.title ?? t('cal.title')}
        fill
        unsaved={isUnsaved || written?.isTouched === true || beside.isUnsaved || (state.quick?.title ?? '').trim() !== ''}
        settings="/?settings=1"
        onSettings={() => run('settings')}
        search={{ placeholder: t('cal.search'), value: beside.asked, commands: COMMANDS.map(({ id, icon }) => ({ id, icon, label: t(`cal.${id}`) })) }}
        onSearch={beside.search}
        onSearchChange={beside.typed}
        onCommand={command}
      >
        <Head title={titleOf(view, day, range, isNarrow, env)} view={view} isNarrow={isNarrow} canUndo={undoStack.length > 0} canRedo={redoStack.length > 0} commands={commands} sizes={['month', 'agenda'].includes(view) ? null : { larger: hours.grow, smaller: hours.shrink }} />
        <Keys commands={commands} onCreate={() => create()} onDo={run} />
        <SideBar
          calendars={model.calendars}
          signals={model.signals}
          day={formatLocalDate(day)}
          onDay={(next) => goto(dayOfIso(next))}
          onCreate={() => create()}
          onShow={show}
          onManage={(what, calendar) => setManaging({ what, calendar })}
          onExport={(id) => void giveFile(`/calendars/${encodeURIComponent(id)}/export`)}
          onReread={(id) => void reread(id)}
          onDo={run}
          isAdding={isAdding}
          onAdding={setAdding}
        />
        <Notes isEmpty={isEmpty} isFailed={loading === 'failed'} onCreate={() => create()} onAdd={() => setAdding(true)} onClose={() => setGreeted(true)} onRetry={retry} />
        <Calendar
          key={view === 'agenda' ? list.visit : 'grid'}
          {...shown}
          {...(view === 'agenda' ? { onEnd: () => list.longer(model.entries.length) } : {})}
          {...(selected ? { selected } : {})}
          {...(draft ? { draft } : {})}
          lanes={beside.lanes}
          sideBySide={isBySide}
          {...(chosen ? { menu: wholeMenuOf(chosen.main, model.calendars, env) } : {})}
          {...(beside.interval ? { suggestion: spanOfInterval(beside.interval, displayZone) } : {})}
          newSignal={model.signals.get(state.quick?.calendarId ?? '') ?? 'blue'}
          {...(prefs.secondZone ? { secondTimeZone: prefs.secondZone } : {})}
          workHours={prefs.work.map(({ day: weekday, start, end }) => ({ from: start, to: end, weekdays: [weekday] }))}
          weekNumbers={prefs.showWeekNumbers}
          phoneDays={7}
          hourHeight={hours.shown}
          onZoom={hours.show}
          linked={asked.event !== undefined}
          pager={false}
          onSelect={(id) => dispatch({ type: 'select', id })}
          onOpen={open}
          onCreate={(span) => (written ? editor.place(span) : actions.createAt(span, NOWHERE))}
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
          onDate={(next) => goto(dayOfIso(next))}
          onDay={(next) => onPlace({ view: 'day', day: dayOfIso(next) })}
          onMonth={(next) => onPlace({ view: 'month', day: dayOfIso(next) })}
          onEdit={(id) => editEntry(id)}
          onChoose={({ id, item }) => {
            const meeting = model.byKey.get(id)
            if (meeting) choose(item, cardActions(meeting))
          }}
          onClose={close}
        >
          {state.quick && quick.facts ? (
            <Quick
              quick={state.quick}
              calendars={model.calendars}
              signals={model.signals}
              guests={quick.guests}
              unclear={quick.unclear}
              facts={quick.facts}
              onChange={(change) => state.quick && dispatch({ type: 'quick', value: { ...state.quick, ...change } })}
              onSave={save}
              onMore={more}
            />
          ) : opened ? (
            <EventCard key={opened.main.id} meeting={opened} calendars={model.calendars} signals={model.signals} actions={cardActions(opened)} />
          ) : null}
        </Calendar>
        {isPrinting ? <Paper title={titleOf(view, day, range, false, env)} shown={shown} onDone={() => setPrinting(false)} /> : null}
        {written ? <Editor key={editor.round} written={written} editor={editor} calendars={model.calendars} signals={model.signals} onFile={(link) => giveLink(link, written.base?.occurrenceId?.split('#')[0] ?? null)} onCopy={copy} onRemove={removeEdited} /> : beside.panel}
        <Questions view={state} dispatch={dispatch} occurrences={model.occurrences} actions={actions} words={words} onRemoved={closeEdited} />
        <ManagingDialog managing={managing} calendars={model.calendars} reload={reload} tell={tell} onClose={() => setManaging(null)} />
        <Overlay shown={overlay} day={day} onGo={goto} tell={tell} onClose={() => setOverlay(null)} />
        <DueNotices state={due} onOpen={({ occurrence }) => wish(occurrence.source.uid, occurrence.startMs)} />
        {told ? <Toast key={told.at} message={told.message.slice(0, 500)} {...(told.action ? { action: told.action.label, onAction: told.action.run } : {})} {...(told.second ? { second: told.second.label, onSecond: told.second.run } : {})} /> : null}
        <Exported open={isFileWaiting} onClose={() => {
          setFileWaiting(false)
          void visit('get', '/')
        }} />
      </Page>
    </CalendarEnvContext.Provider>
  )
}
