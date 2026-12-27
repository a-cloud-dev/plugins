import { Button, Calendar, Callout, Dialog, FileLink, Page, Row, Toast, useEffect, useNarrow, useReducer, useState, useT, useVisit } from '@a-cloud/ui'
import { calendarsApi } from '@/app/data/calendars'
import type { Link } from '@/app/engine/model'
import { dayNumberOf, dayOfIso, formatLocalDate, MS_MINUTE, zoneTable } from '@/app/engine/time'
import { draftFromOccurrence, type EditorDraft } from '@/app/state/editorDraft'
import { CalendarEnvContext, useStoreState } from '@/app/state/env'
import { usualMinutes } from '@/app/state/reminders'
import { createTaskActions } from '@/app/state/taskActions'
import { initialViewState, reduceView } from '@/app/state/viewState'
import { createActions } from '@/app/views/pageActions'
import { signalFor } from '@/app/ui/palette'
import { fileKey } from '@/app/ui/links'
import { spanOfInterval } from '@/ui/schedule/items'
import { COMMANDS } from '../commands.ts'
import { pathOf } from '../shown.ts'
import { DueNotices, useDue } from './Due.tsx'
import type { CalendarProps, SuiteState } from './env.ts'
import { EventCard, type CardActions } from './EventCard.tsx'
import { Head, Keys } from './Head.tsx'
import { useKeptEvents } from './kept.ts'
import type { Meeting } from './meetings.ts'
import { Questions } from './Questions.tsx'
import { Quick } from './Quick.tsx'
import { SideBar } from './SideBar.tsx'
import { spanOf, useModel } from './useModel.ts'
import { useNotices } from './useNotices.ts'
import { useQuick } from './useQuick.ts'
import { useWanted } from './useWanted.ts'
import { daysOf, kitView, PHONE_VIEWS, rangeOf, stepOf, titleOf, type ShownView } from './views.ts'

const HALF_HOUR_MS = 30 * MS_MINUTE
const MORNING = 9 * 60
const NOWHERE = { x: 0, y: 0 }

export type Place = { view: ShownView; day: number }
type Props = { page: CalendarProps; suite: SuiteState; place: Place; onPlace: (place: Place) => void; onFrame: (path: string, draft?: EditorDraft) => void }

export function Suite({ page, suite, place, onPlace, onFrame }: Props) {
  const { env, told, tell, isUnsaved } = suite
  const { store, displayZone, now, prefs, weekStart } = env
  const t = useT()
  const visit = useVisit()
  const isNarrow = useNarrow()
  const [state, dispatch] = useReducer(reduceView, undefined, () => initialViewState(place.day, 'week'))
  const { view, day } = place
  const range = rangeOf(view, day, weekStart)
  const model = useModel(env, range)
  const { loading, retry } = useKeptEvents(store, page.drawn, spanOf(range, displayZone), page.seen, () => {
    void env.tasks.load()
    void calendarsApi.list().then((calendars) => store.setCalendars(calendars), () => undefined)
  })
  const { undoStack, redoStack } = useStoreState(store)
  const quick = useQuick(env, state)
  const actions = createActions({ env, view: state, dispatch, occurrences: model.occurrences, parse: quick.parse, nowLocal: zoneTable(displayZone).instantToLocal(now), named: quick.named })
  const taskActions = createTaskActions(env)
  const today = dayNumberOf(zoneTable(displayZone).instantToLocal(now))
  const show = (id: string, isShown: boolean) => {
    store.setCalendarVisible(id, isShown)
    calendarsApi.show(id, isShown).catch(() => tell(env.t('cal.toast.failed')))
  }
  const goto = (next: number) => onPlace({ view, day: next })
  const put = (action: Parameters<typeof dispatch>[0]) => {
    if (action.type === 'goto') goto(action.day)
    dispatch(action)
  }
  const { hold } = useNotices({ env, range, seen: new Set(model.meetings.map(({ main }) => main.source.uid)), tell, onShow: (id) => show(id, true), dispatch })
  const wish = useWanted({ env, meetings: model.meetings, dispatch: put, onShow: (id) => show(id, true) })
  const due = useDue(env)

  const create = (title = '') => {
    const days = daysOf(view, day, weekStart)
    const at = days.length === 0 ? day : days.includes(today) ? today : (days[0] ?? today)
    const soon = Math.round(zoneTable(displayZone).instantToLocal(Math.ceil((now + MS_MINUTE) / HALF_HOUR_MS) * HALF_HOUR_MS) / MS_MINUTE)
    const start = at === today ? soon : at * 1440 + MORNING
    actions.openQuick({ start, end: start + usualMinutes(prefs), allDay: false }, NOWHERE, [], title)
  }
  const { asked } = page
  const path = pathOf(asked)
  useEffect(() => {
    if (asked.new === '1') create(asked.title ?? '')
    if (asked.event) wish(asked.event, typeof asked.at === 'number' ? asked.at * 1000 : null)
    else if (typeof asked.at === 'number') goto(dayNumberOf(zoneTable(displayZone).instantToLocal(asked.at * 1000)))
  }, [path])

  const changeView = (next: string) => {
    if (next === 'year') return onFrame('/?view=year')
    const known = [...PHONE_VIEWS, '4days', 'workweek'] as const
    const chosen = known.find((one) => one === next)
    if (!chosen) return
    onPlace({ view: chosen, day })
    const phoneView = PHONE_VIEWS.find((one) => one === chosen)
    if (isNarrow && phoneView) prefs.update({ phoneView }).catch(() => undefined)
  }
  const commands = { today: () => goto(today), previous: () => goto(stepOf(view, day, -1)), next: () => goto(stepOf(view, day, 1)), undo: () => store.undo(), redo: () => store.redo(), view: changeView }
  const doInFrame = (command: string) => onFrame(command === 'side' ? '/?side=1' : `/?do=${command}`)
  const command = (id: string) => (id === 'create' ? create() : id === 'today' ? commands.today() : doInFrame(id))
  const giveFile = (address: string) => void visit('get', address)
  const close = () => {
    dispatch({ type: 'popover', value: null })
    dispatch({ type: 'quick', value: null })
  }
  const inFrame = ({ main }: Meeting, more = '') => onFrame(`/?event=${encodeURIComponent(main.source.uid)}&at=${Math.floor(main.startMs / 1000)}${more}`)
  const cardActions = (meeting: Meeting): CardActions => ({
    edit: () => inFrame(meeting, '&edit=1'),
    remove: () => actions.requestDelete(meeting.main),
    duplicate: (calendarId) => onFrame('/?', { ...draftFromOccurrence(meeting.main, displayZone), occurrenceId: null, calendarId, repeat: 'none', recurrenceRule: undefined }),
    color: (color) => actions.requestEdit('edited', meeting.main, { color }),
    more: () => inFrame(meeting),
    answer: (said) => actions.rsvp(meeting.main, said),
    accept: (proposed) => actions.accept(meeting.main, proposed),
    file: (link: Link) => giveFile(`/files/${encodeURIComponent(fileKey(link.href) ?? '')}?event=${encodeURIComponent(meeting.main.eventId)}`),
    close,
  })
  const save = () => {
    const written = state.quick
    actions.saveQuick()
    hold(written)
  }
  const more = () => {
    const draft = quick.full()
    if (draft) onFrame('/?', draft)
  }
  const opened = state.popover ? model.byKey.get(state.popover.occurrenceId) : undefined
  const draft = state.quick && quick.interval ? { ...spanOfInterval(quick.interval, displayZone), title: (quick.parsed?.title || state.quick.title).slice(0, 500), signal: model.signals.get(state.quick.calendarId) ?? signalFor('') } : undefined
  const selected = opened?.main.id ?? state.selectedId
  const open = (id: string) => {
    if (model.tasks.has(id)) doInFrame('tasks')
    else actions.open(id, NOWHERE)
  }
  return (
    <CalendarEnvContext.Provider value={env}>
      <Page
        title={titleOf(view, day, range, isNarrow, env)}
        tabTitle={due.title ?? t('cal.title')}
        fill
        unsaved={isUnsaved || (state.quick?.title ?? '').trim() !== ''}
        settings="/?settings=1"
        onSettings={() => doInFrame('settings')}
        search={{ placeholder: t('cal.search'), commands: COMMANDS.map(({ id, icon }) => ({ id, icon, label: t(`cal.${id}`) })) }}
        onSearch={(text) => (text === '' ? undefined : onFrame(`/?q=${encodeURIComponent(text)}`))}
        onCommand={command}
      >
        <Head title={titleOf(view, day, range, isNarrow, env)} view={view} isNarrow={isNarrow} canUndo={undoStack.length > 0} canRedo={redoStack.length > 0} commands={commands} />
        <Keys commands={commands} onCreate={() => create()} onDo={doInFrame} />
        <SideBar
          calendars={model.calendars}
          signals={model.signals}
          day={formatLocalDate(day)}
          onDay={(next) => goto(dayOfIso(next))}
          onCreate={() => create()}
          onShow={show}
          onManage={(what, calendar) => onFrame(`/?side=1${what === 'import' ? '' : `&manage=${what}`}${calendar ? `&calendar=${encodeURIComponent(calendar)}` : ''}`)}
          onExport={(id) => giveFile(`/calendars/${encodeURIComponent(id)}/export`)}
          onDo={doInFrame}
        />
        {loading === 'failed' ? (
          <Callout tone="danger" title={env.t('cal.load.failed')}>
            <Button onPress={retry}>{env.t('cal.load.retry')}</Button>
          </Callout>
        ) : null}
        <Calendar
          label={t('cal.title')}
          {...kitView(view, weekStart, prefs.showWeekends)}
          date={formatLocalDate(day)}
          entries={model.entries}
          {...(selected ? { selected } : {})}
          {...(draft ? { draft } : {})}
          newSignal={model.signals.get(state.quick?.calendarId ?? '') ?? 'blue'}
          timeZone={displayZone}
          {...(prefs.secondZone ? { secondTimeZone: prefs.secondZone } : {})}
          workHours={prefs.work.map(({ day: weekday, start, end }) => ({ from: start, to: end, weekdays: [weekday] }))}
          weekNumbers={prefs.showWeekNumbers}
          clock={prefs.clock}
          phoneDays={7}
          pager={false}
          onSelect={(id) => dispatch({ type: 'select', id })}
          onOpen={open}
          onCreate={(span) => actions.createAt(span, NOWHERE)}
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
          onClose={close}
        >
          {state.quick && quick.interval ? (
            <Quick
              quick={state.quick}
              calendars={model.calendars}
              signals={model.signals}
              parsed={quick.parsed}
              guests={quick.guests}
              unclear={quick.unclear}
              interval={quick.interval}
              onTitle={(title) => state.quick && dispatch({ type: 'quick', value: { ...state.quick, title } })}
              onCalendar={(calendarId) => state.quick && dispatch({ type: 'quick', value: { ...state.quick, calendarId } })}
              onSave={save}
              onMore={more}
            />
          ) : opened ? (
            <EventCard key={opened.main.id} meeting={opened} calendars={model.calendars} signals={model.signals} actions={cardActions(opened)} />
          ) : null}
        </Calendar>
        <Questions view={state} dispatch={dispatch} occurrences={model.occurrences} actions={actions} />
        <DueNotices state={due} onOpen={({ occurrence }) => wish(occurrence.source.uid, occurrence.startMs)} />
        {told ? <Toast key={told.at} message={told.message.slice(0, 500)} {...(told.action ? { action: told.action.label, onAction: told.action.run } : {})} /> : null}
        <Dialog title={t('cal.export.ready')} open={page.exported} onClose={() => void visit('get', '/')}>
          <FileLink label={t('cal.export.save')} file="export" />
          <Row>
            <Button onPress={() => void visit('get', '/')}>{t('cal.close')}</Button>
          </Row>
        </Dialog>
      </Page>
    </CalendarEnvContext.Provider>
  )
}
