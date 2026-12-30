import { markText, type Mark } from '../model/change.ts'
import { keptText } from './log.ts'
import type { Shared, Stored } from './roles.ts'

const LOOSE_STEPS = 2000
const PATIENCE = 4

export class Keeper {
  private timer: ReturnType<typeof setTimeout> | null = null
  private due = 0
  private isSaving = false
  private isFull = false
  private asked = 0
  private isAgain = false
  private fails = 0
  private mark: Mark | null = null

  constructor(
    private shared: Shared,
    private note: (text: string) => Promise<boolean>,
    private moved: () => Promise<void>,
    public version: string,
  ) {}

  marked(mark: Mark): void {
    this.version = mark.version
    this.mark = mark
    this.due = 0
    if (!this.shared.board.isBehind) this.shared.store.set({ saved: 'saved' })
  }

  plan(): void {
    const { board, times, members, store, isSettled } = this.shared
    if (this.timer) clearTimeout(this.timer)
    this.timer = null
    if (!isSettled() || !board.isBehind || this.isSaving) return
    if (store.get().saved === 'saved') store.set({ saved: 'waiting' })
    const now = Date.now()
    if (this.due === 0) this.due = now + times.longest
    const late = members.leads ? 0 : times.longest
    this.timer = setTimeout(() => void this.keep(), Math.max(0, Math.min(times.rest, this.due - now) + late))
  }

  again(): void {
    this.isAgain = true
    this.shared.bell.ring()
  }

  stop(): void {
    if (this.timer) clearTimeout(this.timer)
  }

  async keep(): Promise<void> {
    const { board, shelf, members, sender, store, times, bell, log, isSettled } = this.shared
    if (!isSettled() || this.isSaving || !members.writes || !board.isBehind || sender.isShut) return
    this.isSaving = true
    this.isAgain = false
    const upto = log.end
    const { outcome, version } = await shelf.store({ things: board.settled(), meta: board.meta }, this.version).catch((): Stored => ({ outcome: 'failed', version: null }))
    this.due = 0
    if (outcome === 'saved' && version) {
      this.version = version
      this.mark = { version, upto }
      await this.trim()
      await this.note(markText({ version, upto }))
    }
    if (outcome === 'conflict') await this.moved()
    if (outcome === 'refused' || outcome === 'failed' || outcome === 'missing') {
      store.set({ saved: outcome })
      this.fails += 1
      await bell.until(() => sender.isShut || this.isAgain, Math.min(times.longest, times.rest * 2 ** this.fails))
    } else this.fails = 0
    this.isSaving = false
    this.plan()
  }

  full(): void {
    if (this.isFull) return
    this.isFull = true
    setTimeout(() => (this.isFull = false), this.shared.times.known)
    if (!this.shared.members.leads) {
      void this.shared.live()?.signal('full').catch(() => undefined)
      this.asked += 1
      if (this.asked < PATIENCE) return
    }
    this.asked = 0
    void this.trim().then(() => this.keep())
  }

  private async trim(): Promise<void> {
    const { log, live } = this.shared
    const room = live()
    if (!room || !this.mark || this.mark.upto <= log.kept || (!this.isFull && log.size < LOOSE_STEPS)) return
    const { upto, version } = this.mark
    await room.snapshot(upto, keptText({ version, seen: log.known })).then(
      () => {
        log.kept = upto
        log.size = 0
      },
      () => undefined,
    )
  }
}
