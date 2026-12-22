import { toggled } from './rooms'

export type NewChatState = { direct: boolean; encrypted: boolean; name: string; topic: string; members: string[]; busy: boolean }

export type NewChatAction = { type: 'reset' } | { type: 'encryption'; encrypted: boolean } | { type: 'kind'; direct: boolean } | { type: 'name'; name: string } | { type: 'topic'; topic: string } | { type: 'toggle'; username: string } | { type: 'busy'; busy: boolean }

export const NEW_CHAT: NewChatState = { direct: true, encrypted: false, name: '', topic: '', members: [], busy: false }

export function initialNewChat(members: readonly string[] = []): NewChatState {
  const unique = [...new Set(members.filter(Boolean))]
  return { ...NEW_CHAT, direct: unique.length <= 1, members: unique }
}

export function newChatReducer(state: NewChatState, action: NewChatAction): NewChatState {
  switch (action.type) {
    case 'reset':
      return NEW_CHAT
    case 'encryption':
      return { ...state, encrypted: action.encrypted }
    case 'kind':
      return { ...state, direct: action.direct, members: action.direct ? state.members.slice(0, 1) : state.members }
    case 'name':
      return { ...state, name: action.name }
    case 'topic':
      return { ...state, topic: action.topic }
    case 'toggle':
      return { ...state, members: toggled(state.members, action.username, state.direct) }
    case 'busy':
      return { ...state, busy: action.busy }
  }
}

export function newChatReady(state: NewChatState): boolean {
  return !state.busy && (state.direct ? state.members.length === 1 : state.name.trim() !== '')
}
