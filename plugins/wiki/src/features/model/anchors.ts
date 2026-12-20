import type { CommentAnchor } from '@/features/richtext'
import type { WikiComment } from '@/types/api'

export type Anchor = { quote: string; blockId: string | null }

export function readAnchor(value: WikiComment['anchor']): Anchor | null {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) return null
  const { quote, blockId } = value
  return typeof quote === 'string' && quote.length > 0 ? { quote, blockId: typeof blockId === 'string' ? blockId : null } : null
}

export function anchorsOf(comments: readonly WikiComment[], active: number | null): CommentAnchor[] {
  return comments.flatMap((comment) => {
    const anchor = readAnchor(comment.anchor)
    return anchor && comment.parentId === null && comment.resolvedAt === null ? [{ id: comment.id, quote: anchor.quote, blockId: anchor.blockId, active: comment.id === active }] : []
  })
}
