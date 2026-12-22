import { Adoption } from './adoption'
import { postFocus } from './focus'
import { later } from '@/ui/timers'
import { HttpFailure } from '@/http/client'
import type { AdoptedBase, CollabEvent, Focus, SubmitOp } from '@/types/api'
import { storeCheckpoint } from './checkpoint'
import { withLock } from './lock'
import { Outbox, type AnchoredHost } from './outbox'
import type { CollabSnapshot, OpEvent, Timers, Transport } from './types'

const BATCH = 100
const BACKOFF = [500, 1000, 2000, 5000, 10000, 15000]
const RETRY_POST_MS = 1000
const FOCUS_MS = 100
const CHECKPOINT_MS = 2000
const DRAIN_STEPS = 50
const DRAIN_MS = 100

export type CollabOptions = {
  fileId: number
  revision: string
  userId: number
  host: AnchoredHost
  transport: Transport
  timers?: Timers
  onSnapshotDue?: (upToSeq: number) => void
  onChange?: () => void
}

const realTimers: Timers = { later }

export class CollabClient {
  private readonly rebaser: Outbox
  private inbound: Promise<void> = Promise.resolve()
  revision: string
  private rebased = ''
  private readonly adoption = new Adoption()
  private cancelCheckpoint: (() => void) | null = null
  private checkpointing = false
  private readonly timers: Timers
  private readonly listeners = new Set<() => void>()
  private control: AbortController | null = null
  private epoch: number | null = null
  connection = ''
  private inflight = false
  private stopped = false
  private attempts = 0
  private cancelRetry: (() => void) | null = null
  private cancelFocus: (() => void) | null = null
  private state: CollabSnapshot = {
    status: 'connecting',
    permission: 'edit',
    you: null,
    roster: [],
    pending: 0,
    head: 0,
    saved: 0,
  }

  constructor(private readonly options: CollabOptions) {
    this.rebaser = new Outbox(options.host, options.userId, '')
    this.rebaser.nameOf = (userId) => this.state.roster.find((participant) => participant.userId === userId)?.name
    this.timers = options.timers ?? realTimers
    this.revision = options.revision
  }

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener)
    return () => this.listeners.delete(listener)
  }

  getSnapshot = (): CollabSnapshot => this.state

  start(): void {
    this.stopped = false
    void this.connect()
  }

  stop(): void {
    this.stopped = true
    for (const stop of [() => this.control?.abort(), this.cancelRetry, this.cancelFocus, this.cancelCheckpoint]) stop?.()
  }

  async checkpoint(): Promise<boolean> {
    const upToSeq = this.rebaser.lastSeq
    if (!this.options.transport.checkpoint || this.epoch === null || this.checkpointing || upToSeq <= this.state.saved || this.state.permission === 'view') return false
    this.checkpointing = true
    try {
      const stored = await storeCheckpoint(this.options.transport, this.options.fileId, { epoch: this.epoch, upToSeq }, this.revision)
      this.revision = stored.revision
      this.publish({ saved: stored.upToSeq })
      return true
    } catch {
      return false
    } finally {
      this.checkpointing = false
    }
  }

  private leads(): boolean {
    const first = this.state.roster.map((participant) => participant.connection).sort()[0]
    return first === undefined || first === this.connection
  }

  private scheduleCheckpoint(): void {
    this.cancelCheckpoint?.()
    if (!this.leads()) return
    this.cancelCheckpoint = this.timers.later(() => void this.checkpoint(), CHECKPOINT_MS)
  }

  rebase(revision: string): void {
    if (this.stopped || (this.state.status === 'reset' && this.rebased === revision)) return
    ;[this.rebased, this.revision, this.epoch] = [revision, revision, null]
    this.publish({ status: 'connecting' })
    this.reconnect()
  }

  beginSave(): void {
    this.adoption.begin()
  }

  finishSave(base: AdoptedBase | null, revision: string | null): void {
    const late = this.adoption.finish(base)
    if (base) [this.epoch, this.rebaser.lastSeq, this.revision] = [base.epoch, base.baseSeq, revision ?? this.revision]
    if (base) this.publish({ saved: base.baseSeq })
    else if (late) this.publish({ status: 'reset' })
  }

  reconnectNow(): void {
    if (!this.stopped && this.state.status !== 'live' && !this.isTerminal()) this.reconnect()
  }

  private reconnect(): void {
    this.cancelRetry?.()
    this.attempts = 0
    void this.connect()
  }

  async submit(command: string, params: unknown): Promise<boolean> {
    if (this.state.permission === 'view' || this.isTerminal()) return false
    const op = await this.rebaser.local(command, params)
    if (!op) return false
    this.publish({})
    this.flush()
    return true
  }

  submitExclusive(command: string, params: unknown, waiting: (by: string | null) => void): Promise<boolean> {
    const lock = this.options.transport.lock
    if (!lock) return this.submit(command, params)
    return withLock({ lock, fileId: this.options.fileId, connection: this.connection, timers: this.timers, waiting, run: () => this.submit(command, params), drained: () => this.drain() })
  }

  async drain(): Promise<void> {
    for (let wait = 0; wait < DRAIN_STEPS && (this.inflight || this.rebaser.unsent(1).length > 0); wait += 1) {
      await new Promise<void>((resolve) => this.timers.later(resolve, DRAIN_MS))
    }
  }

  setFocus(focus: Focus | null): void {
    this.cancelFocus?.()
    this.cancelFocus = this.timers.later(() => {
      if (this.state.status === 'live' || this.state.status === 'view') postFocus(this.options.transport, this.options.fileId, this.connection, focus)
    }, FOCUS_MS)
  }

  private isTerminal(): boolean {
    return this.state.status === 'revoked' || this.state.status === 'reset'
  }

  private publish(patch: Partial<CollabSnapshot>): void {
    this.state = {
      ...this.state,
      ...patch,
      pending: this.rebaser.pending.length,
      head: this.rebaser.lastSeq,
    }
    for (const listener of this.listeners) listener()
    this.options.onChange?.()
  }

  private url(): string {
    const base = `/editing/${this.options.fileId}/stream`
    if (this.epoch === null) return `${base}?revision=${encodeURIComponent(this.revision)}`
    return `${base}?since=${this.rebaser.lastSeq}&epoch=${this.epoch}`
  }

  private async connect(): Promise<void> {
    this.control?.abort()
    const control = new AbortController()
    this.control = control
    if (!this.isTerminal()) this.publish({ status: this.attempts > 0 ? 'offline' : 'connecting' })
    try {
      await this.options.transport.open(this.url(), control.signal, (event) => this.handle(event))
    } catch (cause) {
      if (cause instanceof HttpFailure && cause.status === 404) this.publish({ status: 'revoked' })
    }
    if (this.stopped || control !== this.control || this.isTerminal()) return
    this.publish({ status: 'offline' })
    const wait = BACKOFF[Math.min(this.attempts, BACKOFF.length - 1)] ?? 15000
    this.attempts += 1
    this.cancelRetry = this.timers.later(() => void this.connect(), wait)
  }

  private handle(event: CollabEvent): void {
    this.inbound = this.inbound.then(() => this.process(event))
  }

  private async receive(event: OpEvent): Promise<void> {
    if ((await this.rebaser.receive(event)) === 'gap') this.control?.abort()
    this.publish({})
    this.flush()
    this.scheduleCheckpoint()
  }

  private async process(event: CollabEvent): Promise<void> {
    switch (event.type) {
      case 'hello':
        return this.hello(event)
      case 'op':
        return this.receive(event)
      case 'presence':
        return this.publish({
          roster: [...this.state.roster.filter((p) => p.connection !== event.participant.connection), event.participant],
        })
      case 'left':
        return this.publish({
          roster: this.state.roster.filter((p) => p.connection !== event.connection),
        })
      case 'role':
        this.publish({
          permission: event.permission,
          status: event.permission === 'view' ? 'view' : 'live',
        })
        return this.flush()
      case 'revoked':
        return this.publish({ status: 'revoked' })
      case 'reset':
        return this.adoption.reset(event.epoch) === 'apply' ? this.publish({ status: 'reset' }) : undefined
      case 'snapshot_due':
        this.options.onSnapshotDue?.(event.upToSeq)
        void this.checkpoint()
        return undefined
      case 'throttled':
        return undefined
    }
  }

  private async hello(event: Extract<CollabEvent, { type: 'hello' }>): Promise<void> {
    await this.rebaser.join(event.you.connection)
    await this.options.host.setAuthorName?.(event.you.name)
    if (this.epoch === null) {
      this.rebaser.lastSeq = event.baseSeq
      this.state = { ...this.state, saved: event.baseSeq }
    }
    this.epoch = event.epoch
    this.connection = event.you.connection
    this.attempts = 0
    this.inflight = false
    this.rebaser.markAllUnsent()
    this.publish({
      status: event.permission === 'view' ? 'view' : 'live',
      permission: event.permission,
      you: event.you,
      roster: event.roster,
    })
    this.flush()
  }

  private flush(): void {
    if (this.inflight || this.epoch === null || (this.state.status !== 'live' && this.state.status !== 'view')) return
    if (this.state.permission === 'view') return
    const ops = this.rebaser.unsent(BATCH)
    if (!ops.length) return
    const body = {
      connection: this.connection,
      epoch: this.epoch,
      ops: ops.map((op): SubmitOp => ({ clientOpId: op.id, baseSeq: op.baseSeq, command: op.command, params: op.params })),
    }
    this.inflight = true
    this.rebaser.markSent(ops.map((op) => op.id))
    this.options.transport
      .post(`/editing/${this.options.fileId}/ops`, body)
      .then(() => {
        this.inflight = false
        this.flush()
      })
      .catch((cause: unknown) => this.postFailed(cause, ops.map((op) => op.id)))
  }

  private postFailed(cause: unknown, ids: string[]): void {
    this.inflight = false
    for (const op of this.rebaser.pending) if (ids.includes(op.id)) op.sent = false
    const status = cause instanceof HttpFailure ? cause.status : 0
    if (status === 409) this.publish({ status: 'reset' })
    else if (status === 404) this.publish({ status: 'revoked' })
    else if (status === 403) this.publish({ status: 'view', permission: 'view' })
    else this.cancelRetry = this.timers.later(() => this.flush(), RETRY_POST_MS)
  }
}
