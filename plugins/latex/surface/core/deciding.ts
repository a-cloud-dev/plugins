import type { ChangeSet } from '@codemirror/state'
import type { Shared } from './shared.ts'

export type Decided = 'done' | 'already' | 'gone' | 'long'
export type Decision = { id: string; isIn: boolean; file: string; find: () => ChangeSet | null }
type Send = (operations: string[], options: { after: number; batch: string }) => Promise<{ outcome: 'stored' | 'behind' | 'full' }>
type Waiting = { decision: Decision; finish: (how: Decided) => void; batch: string | null }

export class Deciding {
  private readonly shared: Shared
  private readonly waiting: Waiting[] = []

  constructor(shared: Shared) {
    this.shared = shared
  }

  get isWaiting(): boolean {
    return this.waiting.length > 0
  }

  add(decision: Decision): Promise<Decided> {
    return new Promise((finish) => this.waiting.push({ decision, finish, batch: null }))
  }

  heard(batches: ReadonlySet<string>): void {
    for (const one of [...this.waiting]) if (one.batch !== null && batches.has(one.batch)) this.end(one, 'done')
  }

  tooMuch(): void {
    const [one] = this.waiting
    if (one) this.end(one, 'long')
  }

  private end(one: Waiting, how: Decided): void {
    const at = this.waiting.indexOf(one)
    if (at >= 0) this.waiting.splice(at, 1)
    one.finish(how)
  }

  async next(send: Send, named: () => string): Promise<'full' | null> {
    const [one] = this.waiting
    if (!one) return null
    const { id, isIn, file, find } = one.decision
    if (this.shared.decided(id) === isIn) return this.end(one, one.batch === null ? 'already' : 'done'), null
    const changes = find()
    if (!changes) return this.end(one, 'gone'), null
    one.batch = named()
    const { outcome } = await send([this.shared.deciding(file, changes, id, isIn)], { after: this.shared.version, batch: one.batch })
    return outcome === 'full' ? 'full' : null
  }
}
