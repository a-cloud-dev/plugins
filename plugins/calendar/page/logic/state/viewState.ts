import type { Interval } from '@/schedule/types'
import type { EventPatch, RecurrenceRule, Said } from '../engine/model'
import type { EditorDraft, Guest } from './editorDraft'
import type { RepeatChoice } from './repeat'

export type Anchor = { x: number; y: number }

export type PendingEdit = {
  label: string
  eventId: string
  recurrenceId: string | null
  patch: EventPatch
  rules?: RecurrenceRule[]
  moveTo?: string
  said?: string
  when?: string
  isWritten?: boolean
}

export type QuickOwn = { interval?: Interval; location?: string; repeat?: RepeatChoice; without?: readonly string[] }

export type ViewState = {
  selectedId: string | null
  popover: (Anchor & { occurrenceId: string; side?: 'left' | 'right' }) | null
  quick: (Anchor & { interval: Interval; minutes: number; title: string; description?: string; calendarId: string; people: string[]; extraGuests?: Guest[]; own?: QuickOwn; side: 'left' | 'right' }) | null
  editor: EditorDraft | null
  editorBase: EditorDraft | null
  scope: PendingEdit | null
  deleting: { eventId: string; recurrenceId: string | null } | null
  answering: { occurrenceId: string; said: Said } | null
}

export type Reopened = { draft: EditorDraft; base: EditorDraft | null; day: number }

export type ViewAction =
  | { type: 'goto'; day: number }
  | { type: 'select'; id: string | null }
  | { type: 'popover'; value: ViewState['popover'] }
  | { type: 'quick'; value: ViewState['quick']; isDone?: true }
  | { type: 'editor'; value: ViewState['editor'] }
  | ({ type: 'reopen' } & Reopened)
  | { type: 'scope'; value: ViewState['scope'] }
  | { type: 'deleting'; value: ViewState['deleting'] }
  | { type: 'answering'; value: ViewState['answering'] }

export const NOTHING_OPEN: ViewState = { selectedId: null, popover: null, quick: null, editor: null, editorBase: null, scope: null, deleting: null, answering: null }

export function reduceView(state: ViewState, action: ViewAction): ViewState {
  switch (action.type) {
    case 'goto':
      return { ...state, popover: null, quick: null }
    case 'select':
      return { ...state, selectedId: action.id }
    case 'popover':
      return { ...state, popover: action.value, quick: null }
    case 'quick':
      return { ...state, quick: action.value, popover: null }
    case 'editor':
      return { ...state, editor: action.value, editorBase: action.value && state.editor ? state.editorBase : action.value, quick: action.value && !state.editor ? null : state.quick, popover: null }
    case 'reopen':
      return { ...state, editor: action.draft, editorBase: action.base, quick: null, popover: null, scope: null }
    case 'scope':
      return { ...state, scope: action.value }
    case 'deleting':
      return { ...state, deleting: action.value, popover: null }
    case 'answering':
      return { ...state, answering: action.value }
  }
}
