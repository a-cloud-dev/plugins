import { createContext, use } from 'react'
import type { ChatMember, ChatMessage } from '@/types/api'
import type { ChatTranslator } from './messages'

export type MessageContext = {
  t: ChatTranslator
  roomId: string
  members: readonly ChatMember[]
  canSend: boolean
  threadRoot: string | null
  onReply: (message: ChatMessage) => void
  onEdit: (message: ChatMessage) => void
  onSave: (message: ChatMessage) => void
}

export const ChatContext = createContext<MessageContext | null>(null)

export function useMessageContext(): MessageContext {
  const value = use(ChatContext)
  if (value === null) throw new Error('ChatContext is missing')
  return value
}
