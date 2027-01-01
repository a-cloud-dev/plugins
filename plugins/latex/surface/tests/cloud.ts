import type { LiveHandlers, LiveOperation, LiveRoom, SurfaceArea } from '@a-cloud/ui/surface'

const MOST_TAKEN = 64 * 1024
const MOST_CLOSING = 60_000
const LATE_MS = 300

type Sent = { after: number; operations: readonly string[]; batch: string }

const bytes = (operations: readonly string[]): number => new TextEncoder().encode(JSON.stringify(operations)).length

export class Cloud {
  readonly log: LiveOperation[] = []
  readonly refusals: number[] = []
  private unanswered: Sent | null = null
  private last: readonly string[] = []
  private isClosed = false
  private handlers: LiveHandlers = {}

  constructor(
    private readonly start: string,
    private readonly most = MOST_TAKEN,
    private readonly mayWrite = true,
  ) {}

  readonly live: SurfaceArea['live'] = {
    join: (_kind, _id, handlers) => {
      this.handlers = handlers
      handlers.onSnapshot?.({ version: 0, write: this.mayWrite, snapshot: { version: 0, data: this.start } })
      return Promise.resolve(this.room)
    },
  }

  tries = 0
  private kept = 0
  private readonly room: LiveRoom = {
    send: async (operations, { after, batch = '' }) => {
      this.last = []
      this.unanswered = { after, operations, batch }
      await new Promise((resolve) => setTimeout(resolve, LATE_MS))
      if (this.isClosed) return new Promise(() => undefined)
      this.unanswered = null
      if (bytes(operations) > this.most) {
        this.refusals.push(bytes(operations))
        throw new Error('Request failed with status 422 (too much at once)')
      }
      const isIn = this.take({ after, operations, batch })
      return { outcome: isIn ? 'stored' : 'behind', version: this.log.length, batch }
    },
    last: (more) => {
      this.last = more
      return Promise.resolve()
    },
    presence: () => Promise.resolve(),
    signal: () => Promise.resolve(),
    snapshot: (version) => {
      this.tries += 1
      if (version <= this.kept) return Promise.reject(new Error('the snapshot failed with status 409'))
      this.kept = version
      return Promise.resolve()
    },
    leave: () => Promise.resolve(),
  }

  private take({ after, operations, batch }: Sent): boolean {
    if (this.log.some((one) => one.batch === batch)) return true
    if (after !== this.log.length) return false
    const taken = operations.map((data, at) => ({ seq: after + at + 1, by: '1', batch, data }))
    this.log.push(...taken)
    if (!this.isClosed) this.handlers.onOps?.(taken)
    return true
  }

  heard(data: string): void {
    const one = { seq: this.log.length + 1, by: '2', batch: `other${this.log.length}`, data }
    this.log.push(one)
    this.handlers.onOps?.([one])
  }

  get asks(): boolean {
    return bytes([...(this.unanswered?.operations ?? []), ...this.last, ...this.last]) > MOST_CLOSING
  }

  close(): void {
    this.isClosed = true
    const sent = this.unanswered
    const rest = this.asks ? [] : this.last
    if (sent && bytes(sent.operations) <= this.most) this.take({ ...sent, operations: [...sent.operations, ...rest] })
    if (rest.length > 0 && !sent) this.take({ after: this.log.length, operations: rest, batch: 'closing' })
  }
}
