import type { Interval } from '@/ui/schedule/machine'
import type { EventPatch, RecurrenceRule, Said } from '../engine/model'
import { LIST_DAYS, longerList, type ViewKind } from './range'
import type { EditorDraft, Guest } from './editorDraft'
import type { RepeatChoice } from './repeat'

export type Anchor = { x: number; y: number }

export type PendingEdit = {
  label: string
  eventId: string
  recurrenceId: string | null
  patch: EventPatch
  rules?: RecurrenceRule[]
  isWritten?: boolean
}

export type QuickOwn = { interval?: Interval; location?: string; repeat?: RepeatChoice; without?: readonly string[] }

export type ViewState = {
  view: ViewKind
  anchorDay: number
  listDays: number
  visit: number
  selectedId: string | null
  popover: (Anchor & { occurrenceId: string; side?: 'left' | 'right' }) | null
  quick: (Anchor & { interval: Interval; minutes: number; title: string; description?: string; calendarId: string; people: string[]; extraGuests?: Guest[]; own?: QuickOwn; side: 'left' | 'right' }) | null
  editor: EditorDraft | null
  editorBase: EditorDraft | null
  scope: PendingEdit | null
  deleting: { eventId: string; recurrenceId: string | null } | null
  answering: { occurrenceId: string; said: Said } | null
  forwarding: string | null
  writing: string | null
  findTime: { open: boolean; people: string[]; duration: number; picked: number | null; relax: boolean }
  tasks: { open: boolean; chosen: string | null }
  shortcuts: boolean
  trash: boolean
  printing: boolean
  hourHeight: number
  secondZone: string | null
  announcement: string
  dismissedAction: object | null
}

export type Place = Pick<ViewState, 'view' | 'anchorDay'>

export type ViewAction =
  | { type: 'view'; view: ViewKind }
  | { type: 'goto'; day: number }
  | { type: 'longerList' }
  | { type: 'gotoView'; day: number; view: ViewKind }
  | { type: 'select'; id: string | null }
  | { type: 'popover'; value: ViewState['popover'] }
  | { type: 'quick'; value: ViewState['quick'] }
  | { type: 'editor'; value: ViewState['editor'] }
  | { type: 'reopen'; draft: EditorDraft; base: EditorDraft | null; place: Place }
  | { type: 'scope'; value: ViewState['scope'] }
  | { type: 'deleting'; value: ViewState['deleting'] }
  | { type: 'answering'; value: ViewState['answering'] }
  | { type: 'forwarding'; value: ViewState['forwarding'] }
  | { type: 'writing'; value: ViewState['writing'] }
  | { type: 'findTime'; value: Partial<ViewState['findTime']> }
  | { type: 'tasks'; value: ViewState['tasks'] }
  | { type: 'shortcuts'; value: boolean }
  | { type: 'trash'; value: boolean }
  | { type: 'printing'; value: boolean }
  | { type: 'hourHeight'; value: number }
  | { type: 'secondZone'; value: string | null }
  | { type: 'announce'; value: string }
  | { type: 'dismiss'; value: object | null }
  | { type: 'closeAll' }

export function initialViewState(today: number, view: ViewKind, secondZone: string | null = null): ViewState {
  return {
    view,
    anchorDay: today,
    listDays: LIST_DAYS,
    visit: 0,
    selectedId: null,
    popover: null,
    quick: null,
    editor: null,
    editorBase: null,
    scope: null,
    deleting: null,
    answering: null,
    forwarding: null,
    writing: null,
    findTime: { open: false, people: [], duration: 60, picked: null, relax: false },
    tasks: { open: false, chosen: null },
    shortcuts: false,
    trash: false,
    printing: false,
    hourHeight: 48,
    secondZone,
    announcement: '',
    dismissedAction: null,
  }
}

export function reduceView(state: ViewState, action: ViewAction): ViewState {
  switch (action.type) {
    case 'view':
      return { ...state, view: action.view, listDays: LIST_DAYS, popover: null, quick: null }
    case 'longerList':
      return { ...state, listDays: longerList(state.listDays) }
    case 'goto':
      return { ...state, anchorDay: action.day, listDays: LIST_DAYS, visit: state.visit + 1, popover: null, quick: null }
    case 'gotoView':
      return { ...state, anchorDay: action.day, view: action.view, listDays: LIST_DAYS, popover: null, quick: null }
    case 'select':
      return { ...state, selectedId: action.id }
    case 'popover':
      return { ...state, popover: action.value, quick: null }
    case 'quick':
      return { ...state, quick: action.value, popover: null }
    case 'editor':
      return { ...state, editor: action.value, editorBase: action.value && state.editor ? state.editorBase : action.value, quick: null, popover: null }
    case 'reopen':
      return { ...state, ...action.place, editor: action.draft, editorBase: action.base, quick: null, popover: null, scope: null }
    case 'scope':
      return { ...state, scope: action.value }
    case 'deleting':
      return { ...state, deleting: action.value, popover: null }
    case 'answering':
      return { ...state, answering: action.value }
    case 'forwarding':
      return { ...state, forwarding: action.value, popover: null }
    case 'writing':
      return { ...state, writing: action.value, popover: null }
    case 'findTime':
      return { ...state, findTime: { ...state.findTime, ...action.value }, tasks: action.value.open ? { open: false, chosen: null } : state.tasks }
    case 'tasks':
      return { ...state, tasks: action.value, findTime: action.value.open ? { ...state.findTime, open: false } : state.findTime }
    case 'printing':
      return { ...state, printing: action.value }
    case 'shortcuts':
      return { ...state, shortcuts: action.value }
    case 'trash':
      return { ...state, trash: action.value }
    case 'hourHeight':
      return { ...state, hourHeight: Math.min(120, Math.max(24, action.value)) }
    case 'secondZone':
      return { ...state, secondZone: action.value }
    case 'announce':
      return { ...state, announcement: action.value }
    case 'dismiss':
      return { ...state, dismissedAction: action.value }
    case 'closeAll':
      return { ...state, popover: null, quick: null, editor: null, scope: null, deleting: null, answering: null, forwarding: null, writing: null, editorBase: null, shortcuts: false, trash: false }
  }
}

export const hourHeightOf = (hourHeight: number, compact: boolean): number => (compact ? Math.round(hourHeight * 0.75) : hourHeight)
