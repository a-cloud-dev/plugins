import type { ChatMessage } from '@/types/api'

export type Target = { mode: 'reply' | 'edit'; message: ChatMessage; scope: string | null }

export function targetIn(target: Target | null, scope: string | null): Target | null {
  return target !== null && target.scope === scope ? target : null
}
