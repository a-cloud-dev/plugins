import type { ChatReaction } from '@/types/api'

export const QUICK_REACTIONS = ['👍', '❤️', '😂', '🎉', '😮', '🙏'] as const

export function orderReactions(reactions: readonly ChatReaction[]): ChatReaction[] {
  return [...reactions].sort((a, b) => b.count - a.count || a.key.localeCompare(b.key))
}

export function reactionNames(reaction: ChatReaction, you: string, limit = 5): string {
  const names = reaction.names.map((name) => name)
  const shown = names.slice(0, limit)
  const rest = names.length - shown.length
  const list = reaction.mine && !shown.includes(you) ? [you, ...shown].slice(0, limit) : shown
  return rest > 0 ? `${list.join(', ')} +${rest}` : list.join(', ')
}

export function afterToggle(reaction: ChatReaction): ChatReaction | null {
  const count = reaction.mine ? reaction.count - 1 : reaction.count + 1
  return count <= 0 ? null : { ...reaction, mine: !reaction.mine, count }
}
