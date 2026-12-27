import { Page, useNarrow, useState, useT } from '@a-cloud/ui'
import { calendarsApi } from '@/data/calendars'
import { dayNumberOf, dayOfIso, formatLocalDate, zoneTable } from '@/engine/time'
import { CalendarEnvContext, useStoreState } from '@/state/env'
import { createTaskActions } from '@/state/taskActions'
import { createActions } from '@/views/pageActions'
import { hasWords } from '@/views/quickFacts'
import { COMMANDS } from '../commands.ts'
import { Around, Telling } from './Around.tsx'
import { createCreating } from './creating.ts'
import { createCalendarActions } from './doings.ts'
import { DueNotices, useDue } from './Due.tsx'
import { Editor } from './Editor.tsx'
import { besideEachOther } from './entries.ts'
import type { CalendarProps, SuiteState } from './env.ts'
import { Grid } from './Grid.tsx'
import { Head, Keys } from './Head.tsx'
import { useKeptEvents } from './kept.ts'
import { createMoving } from './moving.ts'
import { Notes } from './Notes.tsx'
import { createOpening } from './opening.ts'
import { Questions } from './Questions.tsx'
import { SideBar } from './SideBar.tsx'
import { useAsked } from './useAsked.ts'
import { useBeside } from './useBeside.tsx'
import { useEditor } from './useEditor.ts'
import { useFiles } from './useFiles.ts'
import { useHourHeight } from './useHourHeight.ts'
import { useList } from './useList.ts'
import { spanOf, useModel } from './useModel.ts'
import { useNotices } from './useNotices.ts'
import { useQuick } from './useQuick.ts'
import { useView } from './useView.ts'
import { useWanted } from './useWanted.ts'
import { useWindows } from './useWindows.ts'
import { useYear } from './useYear.ts'
import { kitView, rangeOf, titleOf, type Place } from './views.ts'

type Props = { page: CalendarProps; suite: SuiteState; place: Place; onPlace: (place: Place) => void }

function useData({ page, suite: { env, tell }, place }: Props) {
  const { store, displayZone, weekStart } = env
  const list = useList(place.day)
  const range = rangeOf(place.view, place.day, weekStart, list.days)
  const model = useModel(env, range)
  const { loading, retry } = useKeptEvents(store, page.drawn, spanOf(range, displayZone), page.seen, () => {
    void env.tasks.load()
    void calendarsApi.list().then((calendars) => store.setCalendars(calendars), () => undefined)
  })
  return { list, range, model, loading, retry, calendars: createCalendarActions({ env, tell, retry }) }
}

function useSuite(props: Props) {
  const { page, suite, place, onPlace } = props
  const { env, tell } = suite
  const { displayZone, now } = env
  const dayAt = (ms: number) => dayNumberOf(zoneTable(displayZone).instantToLocal(ms))
  const today = dayAt(now)
  const isNarrow = useNarrow()
  const data = useData(props)
  const { model, range, calendars, list, retry } = data
  const goto = (day: number) => onPlace({ view: place.view, day })
  const view = useView(env, tell, goto)
  const { state, dispatch, bring } = view
  const quick = useQuick(env, state)
  const actions = createActions({ env, view: state, dispatch, occurrences: model.occurrences, parse: quick.parse, named: quick.named })
  const taskActions = createTaskActions(env)
  const editor = useEditor({ env, state, dispatch, model, range, day: place.day })
  const files = useFiles(suite, page.exported)
  const beside = useBeside({ env, model, range, day: place.day, editor, taskActions, tell, goto, onExport: () => files.give('/export'), onPick: ({ source, startMs }) => wish(source.uid, startMs) })
  const showCalendar = (id: string) => calendars.show(id, true)
  const wish = useWanted({ env, meetings: model.meetings, dispatch, onShow: showCalendar, onTask: beside.showTask })
  const seen = new Set(model.meetings.map(({ main }) => main.source.uid))
  const { hold } = useNotices({ isCardOpen: state.popover !== null, env, range, seen, tell, onShow: showCalendar, onQuick: bring, words: editor.words, showEvent: wish })
  const shownPlace = beside.isBySide ? { ...place, view: 'day' as const } : place
  const windows = useWindows(beside)
  const creating = createCreating({ env, place: shownPlace, today, view, quick, actions, editor, hold })
  const moving = createMoving({ env, place, today, isNarrow, list, beside, retry, onPlace })
  const opening = createOpening({ env, model, view, editor, actions, beside, files, windows })
  useAsked(page.asked, { create: creating.create, run: windows.run, changeView: moving.view, wish, goto: (at) => goto(dayAt(at)) })
  const command = (id: string) => {
    const hit = beside.offered.find((one) => one.id === id)
    if (hit) hit.run()
    else if (id === 'create') creating.create()
    else if (id === 'today') moving.today()
    else windows.run(id)
  }
  return { ...data, view, quick, actions, taskActions, editor, files, beside, wish, shownPlace, windows, creating, moving, opening, command, goto, isNarrow }
}

type Held = ReturnType<typeof useSuite>

function Side({ held: { model, calendars, creating, windows, files, goto, loading, retry }, isNew, day }: { held: Held; isNew: boolean; day: number }) {
  const [isAdding, setAdding] = useState(false)
  const [isGreeted, setGreeted] = useState(false)
  const isEmpty = isNew && !isGreeted && loading === 'ready' && model.meetings.length === 0
  return (
    <>
      <SideBar
        calendars={model.calendars}
        signals={model.signals}
        day={formatLocalDate(day)}
        onDay={(next) => goto(dayOfIso(next))}
        onCreate={() => creating.create()}
        onShow={calendars.show}
        onPaint={(calendar, color) => void calendars.paint(calendar, color)}
        onManage={(what, calendar) => windows.manage({ what, calendar })}
        onExport={(id) => files.give(`/calendars/${encodeURIComponent(id)}/export`)}
        onReread={(id) => void calendars.reread(id)}
        onDo={windows.run}
        isAdding={isAdding}
        onAdding={setAdding}
      />
      <Notes isEmpty={isEmpty} isFailed={loading === 'failed'} onCreate={() => creating.create()} onAdd={() => setAdding(true)} onClose={() => setGreeted(true)} onRetry={retry} />
    </>
  )
}

export function Suite(props: Props) {
  const { page, suite, place, onPlace } = props
  const { env, tell } = suite
  const { prefs, displayZone, weekStart } = env
  const t = useT()
  const held = useSuite(props)
  const { model, range, list, view, editor, beside, shownPlace, windows, creating, moving, opening, goto, isNarrow } = held
  const { undoStack, redoStack } = useStoreState(env.store)
  const hours = useHourHeight(prefs, () => tell(env.t('cal.toast.failed')))
  const due = useDue(env)
  const counts = useYear(env, shownPlace.view === 'year' ? place.day : null, () => tell(env.t('cal.load.failed')))
  const isList = shownPlace.view === 'agenda'
  const title = titleOf(shownPlace.view, place.day, range, isNarrow, env)
  const entries = shownPlace.view === 'year' ? [] : beside.isBySide ? besideEachOther(model.entries, model.byKey, model.calendars) : model.entries
  const shown = { label: t('cal.title'), ...kitView(shownPlace.view, weekStart, prefs.showWeekends, list.days), date: formatLocalDate(place.day), entries, counts, timeZone: displayZone, clock: prefs.clock }
  const { written } = editor
  return (
    <CalendarEnvContext.Provider value={env}>
      <Page
        title={title}
        tabTitle={due.title ?? t('cal.title')}
        fill
        unsaved={suite.isUnsaved || written?.isTouched === true || beside.isUnsaved || hasWords(view.state.quick)}
        settings="/?settings=1"
        onSettings={() => windows.run('settings')}
        search={{ placeholder: t('cal.search'), value: beside.asked, hits: beside.offered.map(({ run: _run, ...hit }) => hit), commands: COMMANDS.map(({ id, icon }) => ({ id, icon, label: t(`cal.${id}`) })) }}
        onSearch={beside.search}
        onSearchChange={beside.typed}
        onCommand={held.command}
      >
        <Head title={title} view={shownPlace.view} isNarrow={isNarrow} canUndo={undoStack.length > 0} canRedo={redoStack.length > 0} commands={moving} sizes={isList || shownPlace.view === 'month' ? null : { larger: hours.grow, smaller: hours.shrink }} />
        <Keys commands={{ ...moving, edit: opening.editSelected }} onCreate={() => creating.create()} onDo={windows.run} />
        <Side held={held} isNew={page.me.isNew && undoStack.length === 0} day={place.day} />
        <Grid key={isList ? list.visit : 'grid'} {...held} shown={shown} hours={hours} isLinked={page.asked.event !== undefined} onEnd={isList ? () => list.longer(model.entries.length) : null} onPlace={onPlace} onDay={goto} />
        {written ? <Editor key={editor.round} written={written} editor={editor} calendars={model.calendars} signals={model.signals} onFile={(link) => held.files.giveLink(link, written.base?.occurrenceId?.split('#')[0] ?? null)} onCopy={opening.copy} onRemove={opening.removeEdited} /> : beside.panel}
        <Questions view={view.state} dispatch={view.dispatch} occurrences={model.occurrences} actions={held.actions} words={editor.words} onRemoved={opening.closeEdited} />
        <Around windows={windows} files={held.files} calendars={model.calendars} paper={{ title: titleOf(shownPlace.view, place.day, range, false, env), shown }} day={place.day} reload={held.calendars.reload} tell={tell} goto={goto} />
        <DueNotices state={due} onOpen={({ occurrence }) => held.wish(occurrence.source.uid, occurrence.startMs)} />
        <Telling told={suite.told} />
      </Page>
    </CalendarEnvContext.Provider>
  )
}
