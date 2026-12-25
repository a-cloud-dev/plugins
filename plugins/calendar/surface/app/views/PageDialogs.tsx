import type { Dispatch } from 'react'
import { hold } from '@/host/link'
import { notify, notifyError } from '@/ui/hooks/snackbar'
import { useNotice } from '@/ui/hooks/useNotice'
import type { Interval } from '@/ui/schedule/machine'
import type { Occurrence } from '../engine/occurrence'
import type { Scope } from '../engine/series'
import type { QuickParse } from '../nlp/parse'
import { draftFromInterval, draftFromOccurrence, type EditorDraft } from '../state/editorDraft'
import { useEnv } from '../state/env'
import { outOfSight } from '../state/outOfSight'
import { hiddenTargets } from '../state/hidden'
import { isFromOutside } from '../state/forward'
import { alignedPatch, choiceForRule } from '../state/repeat'
import type { Named } from '../state/named'
import { rescuedDraft } from '../state/rescue'
import { remindersFor, withReminders } from '../state/reminders'
import type { ViewAction, ViewState } from '../state/viewState'
import { EventEditor } from '../ui/EventEditor'
import { EventPopover } from '../ui/EventPopover'
import { ForwardDialog } from '../ui/ForwardDialog'
import { QuickCreate } from '../ui/QuickCreate'
import { ScopeDialog } from '../ui/ScopeDialog'
import { ShortcutsDialog } from '../ui/ShortcutsDialog'
import { TrashDialog } from '../ui/TrashDialog'
import { WriteDialog } from '../ui/WriteDialog'
import { guestsOf } from './guests'
import { isChangedByOthers, useKeptWords, type KeptWords } from './keptWords'
import { toastLabel, type createActions } from './pageActions'
import { PrintSheet } from './PrintSheet'
import { saveDraft } from './saveDraft'
import { showEvent } from './showEvent'
import type { CalendarModel } from './useCalendarModel'

type Props = {
  view: ViewState
  dispatch: Dispatch<ViewAction>
  model: CalendarModel
  actions: ReturnType<typeof createActions>
  parsedQuick: QuickParse | null
  named: Named
  quickInterval: Interval | null
  editing: Occurrence | undefined
  popover: Occurrence | null
  onShow: (calendarId: string) => void
}

type Noticed = Pick<Props, 'view' | 'dispatch' | 'model'> & { words: KeptWords }

function useStoreNotices({ view, dispatch, model, words, onShow }: Noticed & Pick<Props, 'onShow'>): void {
  const { store, t, fmt, displayZone } = useEnv()
  const action = model.state.lastAction
  useNotice(action !== null && view.dismissedAction !== action ? action : null, (done) => {
    hiddenTargets(done.changes, model.state.calendars).forEach(onShow)
    const what = toastLabel(done.label, t)
    const isUndone = done.kind === 'undo'
    const text = done.kind === 'commit' ? what : t(isUndone ? 'cal.toast.undone' : 'cal.toast.redone', { what })
    const away = done.kind === 'commit' ? outOfSight(done.changes, model.range, new Set(model.occurrences.map(({ source }) => source.uid)), displayZone) : null
    const show = away ? { label: t('cal.toast.show'), run: () => showEvent(store.uidNow(away.uid), away.startMs) } : undefined
    notify(away ? `${text} · ${fmt.dayMedium(away.day)}` : text, { second: show, action: { label: t(isUndone ? 'cal.redo' : 'cal.undo'), run: () => (isUndone ? store.redo() : store.undo()) } })
    dispatch({ type: 'dismiss', value: done })
  })
  useNotice(model.state.failure, (failure) => {
    if (words.isRefused()) notifyError(t(`cal.toast.${failure}`), { label: t('cal.editor.again'), run: () => words.reopen() }, hold())
    else notifyError(t(`cal.toast.${failure}`))
    store.clearFailure()
  })
}

function Scopes({ view, dispatch, model, actions, words }: Noticed & Pick<Props, 'actions'>) {
  const { store, t } = useEnv()
  const change = (scope: Scope) => {
    const pending = view.scope
    const event = pending ? store.getState().events.get(pending.eventId) : undefined
    dispatch({ type: 'scope', value: null })
    if (!pending || !event) return
    const { label, recurrenceId, patch, rules } = pending
    const commit = () => actions.commitEdit(label, event, recurrenceId, rules ? alignedPatch(event, recurrenceId, patch, rules, scope) : patch, scope, rules)
    if (pending.isWritten) words.sent(commit)
    else commit()
  }
  const remove = (scope: Scope) => {
    const target = view.deleting
    const occurrence = target ? model.occurrenceMap.get(`${target.eventId}#${target.recurrenceId}`) : undefined
    if (occurrence) actions.remove(occurrence, scope)
    dispatch({ type: 'deleting', value: null })
  }
  const answer = (scope: Scope) => {
    const target = view.answering
    const occurrence = target ? model.occurrenceMap.get(target.occurrenceId) : undefined
    if (target && occurrence) actions.answer(occurrence, target.said, scope)
    dispatch({ type: 'answering', value: null })
  }
  const asked = view.answering ? model.occurrenceMap.get(view.answering.occurrenceId) : undefined
  return (
    <>
      {asked ? <ScopeDialog heading={t('cal.scope.answer')} choices={isFromOutside(asked.source) ? ['this', 'all'] : ['this', 'following', 'all']} onChoose={answer} onCancel={() => dispatch({ type: 'answering', value: null })} /> : null}
      {view.scope ? <ScopeDialog heading={t('cal.scope.title')} choices={view.scope.rules ? ['following', 'all'] : ['this', 'following', 'all']} onChoose={change} onCancel={() => (view.scope?.isWritten ? words.reopen() : dispatch({ type: 'scope', value: null }))} /> : null}
      {view.deleting ? <ScopeDialog heading={t('cal.scope.delete')} choices={['this', 'following', 'all']} onChoose={remove} onCancel={() => dispatch({ type: 'deleting', value: null })} /> : null}
    </>
  )
}

function Quick({ view, dispatch, model, actions, parsedQuick, named, quickInterval, words }: Omit<Props, 'editing' | 'popover' | 'onShow'> & { words: KeptWords }) {
  const env = useEnv()
  const { quick } = view
  if (!quick || !quickInterval) return null
  const change = (patch: Partial<typeof quick>) => dispatch({ type: 'quick', value: { ...quick, ...patch } })
  const guests = guestsOf(quick, named.guests, env)
  const fullDraft = (): EditorDraft => {
    const draft = draftFromInterval(quickInterval, quick.calendarId, parsedQuick?.title || quick.title, guests)
    const alerts = remindersFor(env.prefs, quick.calendarId, quickInterval.allDay)
    const rule = parsedQuick?.recurrence ?? undefined
    return { ...draft, alerts, location: parsedQuick?.location ?? '', description: quick.description ?? '', repeat: rule ? choiceForRule(rule, draft.startDate) : 'none', recurrenceRule: rule }
  }
  const save = () => words.hold({ draft: fullDraft(), base: null, place: { view: view.view, anchorDay: view.anchorDay } }, actions.saveQuick)
  return (
    <QuickCreate
      quick={quick}
      calendars={model.state.calendars}
      parsed={parsedQuick}
      guests={guests}
      unclear={named.unclear}
      summary={quickInterval}
      onTitle={(title) => change({ title })}
      onCalendar={(calendarId) => change({ calendarId })}
      onSave={save}
      onMore={() => dispatch({ type: 'editor', value: fullDraft() })}
      onClose={() => dispatch({ type: 'quick', value: null })}
    />
  )
}

export function PageDialogs({ view, dispatch, model, actions, parsedQuick, named, quickInterval, editing, popover, onShow }: Props) {
  const env = useEnv()
  const words = useKeptWords(env.store, dispatch)
  useStoreNotices({ view, dispatch, model, words, onShow })
  const { editor, editorBase } = view
  const rescued = editor ? rescuedDraft(editor, editing, model.state.calendars) : null
  const forwarding = view.forwarding === null ? undefined : model.occurrenceMap.get(view.forwarding)
  const writing = view.writing === null ? undefined : model.occurrenceMap.get(view.writing)
  const save = () => {
    if (!editor) return
    dispatch({ type: 'editor', value: null })
    words.hold({ draft: editor, base: editorBase, place: { view: view.view, anchorDay: view.anchorDay } }, () => saveDraft(rescued ?? editor, editorBase, { env, dispatch, occurrences: model.occurrenceMap }))
  }
  return (
    <>
      <EventPopover
        occurrence={popover}
        anchor={view.popover}
        calendars={model.state.calendars}
        onClose={() => dispatch({ type: 'popover', value: null })}
        onEdit={() => popover && dispatch({ type: 'editor', value: draftFromOccurrence(popover, env.displayZone) })}
        onDelete={() => popover && actions.requestDelete(popover)}
        onCopy={(calendarId) => popover && actions.duplicate(popover, calendarId)}
        onColor={(color) => popover && actions.requestEdit('edited', popover, { color })}
        onForward={() => popover && dispatch({ type: 'forwarding', value: popover.id })}
        onWrite={() => popover && dispatch({ type: 'writing', value: popover.id })}
        onRsvp={(said) => popover && actions.rsvp(popover, said)}
        onAccept={(proposed) => popover && actions.accept(popover, proposed)}
      />
      <Quick view={view} dispatch={dispatch} model={model} actions={actions} parsedQuick={parsedQuick} named={named} quickInterval={quickInterval} words={words} />
      {editor ? (
        <EventEditor
          draft={rescued ?? editor}
          isLost={rescued !== null}
          isChanged={rescued === null && isChangedByOthers(editorBase, editing, env.displayZone)}
          calendars={model.state.calendars}
          base={editorBase}
          onChange={(draft) => dispatch({ type: 'editor', value: { ...withReminders(draft, rescued ?? editor, env.prefs), occurrenceId: editor.occurrenceId } })}
          onSave={save}
          onClose={() => dispatch({ type: 'editor', value: null })}
        />
      ) : null}
      <Scopes view={view} dispatch={dispatch} model={model} actions={actions} words={words} />
      {forwarding ? <ForwardDialog occurrence={forwarding} onClose={() => dispatch({ type: 'forwarding', value: null })} /> : null}
      {writing ? <WriteDialog occurrence={writing} onClose={() => dispatch({ type: 'writing', value: null })} /> : null}
      {view.printing ? <PrintSheet view={view} model={model} onDone={() => dispatch({ type: 'printing', value: false })} /> : null}
      {view.trash ? <TrashDialog onClose={() => dispatch({ type: 'trash', value: false })} /> : null}
      <ShortcutsDialog open={view.shortcuts} onClose={() => dispatch({ type: 'shortcuts', value: false })} />
    </>
  )
}
