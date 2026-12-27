import { foundAgain, newestOf, sameComment, type Comment, type Order, type View } from './model.ts'
import type { Session } from './session.ts'

export type RemarkKind = 'text' | 'answer'

const NOTE = { color: '#ffd84d' }

function still(was: Comment, now: readonly Comment[]): Comment | null {
  return foundAgain(was, now) ?? now.find(({ page, kind, name }) => name !== null && name === was.name && page === was.page && kind === was.kind) ?? null
}

export class Remark {
  held: Comment | null
  private isOwn: boolean
  private isWritten = false

  constructor(
    private session: Pick<Session, 'act' | 'store'>,
    private comment: Comment,
    kind: RemarkKind,
  ) {
    this.isOwn = kind === 'answer'
    this.held = this.isOwn ? null : comment
  }

  async write(words: string): Promise<boolean> {
    let order: Order | null = null
    const acted = await this.session.act(() => (order = this.order(words.trim())))
    if (!order) return true
    if (!acted) return false
    this.held = this.written(order, acted.view)
    this.isWritten = true
    return true
  }

  async takeBack(): Promise<void> {
    if (this.isWritten) await this.write(this.isOwn ? '' : (this.comment.text ?? ''))
  }

  private order(text: string): Order | null {
    const all = this.session.store.get().view.comments
    if (this.held) return this.again(this.held, text, all)
    if (!text) return null
    const under = still(this.comment, all)
    return under ? this.answer(under, text) : this.note(text)
  }

  private again(held: Comment, text: string, all: readonly Comment[]): Order | null {
    const same = foundAgain(held, all)
    if (same) return { on: 'comment', do: text || !this.isOwn ? 'write' : 'remove', page: same.page, index: same.index, ...(text || !this.isOwn ? { text } : {}) }
    if (!text) return null
    const changed = still(held, all)
    this.isOwn = true
    return changed ? this.answer(changed, text) : this.note(text)
  }

  private answer({ page, index }: Comment, text: string): Order {
    return { on: 'comment', do: 'answer', page, index, text }
  }

  private note(text: string): Order {
    const { page, box } = this.comment
    return { on: 'comment', do: 'note', page, at: [box[0], box[1]], text, look: NOTE }
  }

  private written(order: Order, { comments }: View): Comment | null {
    const aim = order as Order & { page: number; index: number }
    if (order.do === 'remove') return null
    if (order.do === 'note') return newestOf(comments, 'Text', aim.page)
    if (order.do === 'write') return comments.find((comment) => sameComment(comment, aim)) ?? null
    const answers = comments.filter(({ answers, state }) => answers && !state && sameComment(aim, answers))
    return answers.reduce<Comment | null>((last, one) => (last && last.index > one.index ? last : one), null)
  }
}
