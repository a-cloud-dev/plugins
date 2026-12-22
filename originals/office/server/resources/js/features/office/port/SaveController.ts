import { SAVE_TIMING, type OfficePort, type SaveOutcome, type SaveStatus, type Scheduler } from './types'

type Listener = () => void

export type SaveControllerOptions<Model, Change> = {
  port: OfficePort<Model, Change>
  revision: string
  scheduler: Scheduler
  merge: (earlier: Change, later: Change) => Change
  checkpointSeconds: number
}

export class SaveController<Model, Change> {
  private status: SaveStatus = { kind: 'saved' }
  private revision: string
  private pending: Change | null = null
  private inFlight: Change | null = null
  private attempt = 0
  private lastCheckpoint: number | null = null
  private cancelTimer: (() => void) | null = null
  private readonly listeners = new Set<Listener>()

  constructor(private readonly options: SaveControllerOptions<Model, Change>) {
    this.revision = options.revision
  }

  subscribe = (listener: Listener): (() => void) => {
    this.listeners.add(listener)
    return () => this.listeners.delete(listener)
  }

  getStatus = (): SaveStatus => this.status

  currentRevision(): string {
    return this.revision
  }

  adopt(revision: string): void {
    this.revision = revision
  }

  whenSettled(options: { stopOnRetrying?: boolean } = {}): Promise<SaveStatus> {
    const waiting = () => this.status.kind === 'dirty' || this.status.kind === 'saving' || (!options.stopOnRetrying && this.status.kind === 'retrying')
    if (!waiting()) return Promise.resolve(this.status)
    return new Promise((resolve) => {
      const off = this.subscribe(() => {
        if (waiting()) return
        off()
        resolve(this.status)
      })
    })
  }

  unsaved(): Change | null {
    if (this.inFlight !== null && this.pending !== null) return this.options.merge(this.inFlight, this.pending)
    return this.inFlight ?? this.pending
  }

  change(delta: Change): void {
    this.pending = this.pending === null ? delta : this.options.merge(this.pending, delta)
    if (this.status.kind === 'conflict' || this.status.kind === 'blocked' || this.inFlight !== null) return
    this.set({ kind: 'dirty' })
    this.schedule(SAVE_TIMING.debounceMs)
  }

  flush(): void {
    if (this.pending === null || this.inFlight !== null) return
    if (this.status.kind === 'conflict' || this.status.kind === 'blocked') return
    this.cancel()
    void this.run(true)
  }

  private set(status: SaveStatus): void {
    this.status = status
    this.listeners.forEach((listener) => listener())
  }

  private cancel(): void {
    this.cancelTimer?.()
    this.cancelTimer = null
  }

  private schedule(ms: number): void {
    this.cancel()
    this.cancelTimer = this.options.scheduler.later(() => {
      this.cancelTimer = null
      void this.run(false)
    }, ms)
  }

  private wantsCheckpoint(forced: boolean): boolean {
    if (forced || this.lastCheckpoint === null) return true
    return this.options.scheduler.now() - this.lastCheckpoint >= this.options.checkpointSeconds * 1000
  }

  private async run(forced: boolean): Promise<void> {
    const change = this.pending
    if (change === null || this.inFlight !== null) return
    const isCheckpoint = this.wantsCheckpoint(forced)
    this.pending = null
    this.inFlight = change
    this.set({ kind: 'saving' })
    const outcome = await this.send(change, isCheckpoint)
    this.inFlight = null
    this.settle(outcome, change, isCheckpoint)
  }

  private async send(change: Change, isCheckpoint: boolean): Promise<SaveOutcome> {
    try {
      return await this.options.port.save({ revision: this.revision, change, isCheckpoint })
    } catch {
      return { kind: 'failed' }
    }
  }

  private restore(sent: Change): void {
    this.pending = this.pending === null ? sent : this.options.merge(sent, this.pending)
  }

  private settle(outcome: SaveOutcome, sent: Change, isCheckpoint: boolean): void {
    switch (outcome.kind) {
      case 'saved':
        this.revision = outcome.revision
        this.attempt = 0
        if (isCheckpoint) this.lastCheckpoint = this.options.scheduler.now()
        if (this.pending === null) {
          this.set({ kind: 'saved' })
          return
        }
        this.set({ kind: 'dirty' })
        this.schedule(SAVE_TIMING.debounceMs)
        return
      case 'conflict':
        this.restore(sent)
        this.set({ kind: 'conflict' })
        return
      case 'blocked':
        this.restore(sent)
        this.set({ kind: 'blocked', reason: outcome.reason })
        return
      case 'failed':
        this.restore(sent)
        this.attempt += 1
        this.set({ kind: 'retrying', attempt: this.attempt })
        this.schedule(Math.min(SAVE_TIMING.retryBaseMs * 2 ** (this.attempt - 1), SAVE_TIMING.retryMaxMs))
        return
    }
  }
}
