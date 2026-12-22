import type { CommittedOp, PendingOp as WirePending } from '@/ui/editor/engine/types'
import type { OpEvent, PendingOp } from './types'

export type Received = 'ack' | 'applied' | 'duplicate' | 'gap'

export type AnchoredHost = {
  anchoredParams: (params: unknown) => Promise<unknown>
  applyPending: (op: WirePending) => Promise<boolean>
  rewindPending: () => Promise<boolean>
  applyCommitted: (op: CommittedOp) => Promise<boolean>
  restoreSelection: (selection: unknown) => Promise<boolean>
  setAuthor: (author: string) => Promise<void>
  setAuthorName?: (name: string) => Promise<void>
}

function selectionOf(anchored: unknown): unknown {
  return typeof anchored === 'object' && anchored !== null && '@at' in anchored ? anchored['@at'] : null
}

let counter = 0

export function newOpId(): string {
  counter += 1
  const random = typeof crypto !== 'undefined' && 'randomUUID' in crypto ? crypto.randomUUID() : `${Date.now().toString(36)}-${Math.random().toString(36).slice(2)}`
  return `${random}-${counter}`
}

export class Outbox {
  lastSeq = 0
  pending: PendingOp[] = []
  private turn: Promise<unknown> = Promise.resolve()

  constructor(
    private readonly host: AnchoredHost,
    private readonly userId: number,
    public connection: string,
    private readonly makeId: () => string = newOpId,
  ) {}

  nameOf: (userId: number) => string | undefined = () => undefined

  async join(connection: string): Promise<void> {
    this.connection = connection
    await this.host.setAuthor(connection)
  }

  private get author(): string {
    return this.connection
  }

  local(command: string, params: unknown): Promise<PendingOp | null> {
    return this.exclusive(() => this.add(command, params))
  }

  receive(event: OpEvent): Promise<Received> {
    return this.exclusive(() => this.commit(event))
  }

  private exclusive<T>(work: () => Promise<T>): Promise<T> {
    const result = this.turn.then(work, work)
    this.turn = result.catch(() => undefined)
    return result
  }

  private async add(command: string, params: unknown): Promise<PendingOp | null> {
    const anchored = await this.host.anchoredParams(params)
    const baseSeq = this.lastSeq
    if (!(await this.host.applyPending({ baseSeq, author: this.author, command, params: anchored }))) return null
    const op: PendingOp = { id: this.makeId(), command, params: anchored, baseSeq, applied: true, sent: false }
    this.pending.push(op)
    return op
  }

  unsent(limit: number): PendingOp[] {
    return this.pending.filter((op) => !op.sent).slice(0, limit)
  }

  markSent(ids: readonly string[]): void {
    for (const op of this.pending) if (ids.includes(op.id)) op.sent = true
  }

  markAllUnsent(): void {
    for (const op of this.pending) op.sent = false
  }

  private async commit(event: OpEvent): Promise<Received> {
    if (event.seq <= this.lastSeq) return 'duplicate'
    if (event.seq !== this.lastSeq + 1) return 'gap'
    const mine = event.userId === this.userId && this.pending.some((op) => op.id === event.clientOpId)
    const selection = mine ? selectionOf(await this.host.anchoredParams({})) : null
    await this.host.rewindPending()
    await this.host.applyCommitted({ seq: event.seq, baseSeq: event.baseSeq, author: event.connection, name: this.nameOf(event.userId), command: event.command, params: event.params })
    this.lastSeq = event.seq
    if (mine) this.pending = this.pending.filter((op) => op.id !== event.clientOpId)
    await this.reapply()
    if (selection) await this.host.restoreSelection(selection)
    return mine ? 'ack' : 'applied'
  }

  private async reapply(): Promise<void> {
    const kept: PendingOp[] = []
    for (const op of this.pending) {
      if (await this.host.applyPending({ baseSeq: op.baseSeq, author: this.author, command: op.command, params: op.params })) kept.push(op)
      else if (op.sent) kept.push({ ...op, applied: false })
    }
    this.pending = kept
  }
}
