import type { ViewState } from '@/app/state/viewState'

type Now = (eventId: string) => string

export function followed(state: ViewState, now: Now): ViewState {
  const event = <Held extends { eventId: string }>(held: Held | null) => (held && now(held.eventId) !== held.eventId ? { ...held, eventId: now(held.eventId) } : held)
  const inId = (id: string) => {
    const at = id.lastIndexOf('#')
    const from = at < 0 ? id : id.slice(0, at)
    const to = now(from)
    return to === from ? id : `${to}${id.slice(from.length)}`
  }
  const occurrence = <Held extends { occurrenceId: string | null }>(held: Held | null) => (held && held.occurrenceId !== null && inId(held.occurrenceId) !== held.occurrenceId ? { ...held, occurrenceId: inId(held.occurrenceId) } : held)
  return {
    ...state,
    selectedId: state.selectedId === null ? null : inId(state.selectedId),
    popover: occurrence(state.popover),
    editor: occurrence(state.editor),
    editorBase: occurrence(state.editorBase),
    scope: event(state.scope),
    deleting: event(state.deleting),
    answering: occurrence(state.answering),
  }
}
