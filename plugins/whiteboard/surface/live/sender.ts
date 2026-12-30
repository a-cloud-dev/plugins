import type { LiveRoom } from '@a-cloud/ui/surface'
import type { Bell } from '../core/bell.ts'
import { entryOf, type Entry, type Log } from './log.ts'

export type Sending = 'stored' | 'refused' | 'closed' | 'late'
type Desk = {
  readonly room: () => LiveRoom | null
  readonly log: Log
  readonly bell: Bell
  readonly answers: () => Promise<boolean>
  readonly onEntry: (entry: Entry) => void
  readonly onFull: () => void
  readonly onCut: (isCut: boolean) => void
  readonly retry: number
  readonly crowd: () => number
}

const SLOWEST = 15
const LATE = 8
const TRIES = 3
const REFUSALS = [400, 403, 413, 422]

function isRefusal(failure: unknown): boolean {
  const [, status] = /status (\d{3})/.exec(failure instanceof Error ? failure.message : '') ?? []
  return REFUSALS.includes(Number(status))
}

export class Sender {
  isShut = false
  private isCut = false

  constructor(private desk: Desk) {}

  async send(text: string, batch: string, isFirst = false): Promise<Sending> {
    let missed = 0
    let refused = 0
    let behind = 0
    let after = 0
    while (!this.isShut) {
      const room = this.desk.room()
      if (!room) return 'closed'
      if (this.desk.log.has(batch)) return 'stored'
      try {
        const { outcome, version } = await room.send([text], { after: Math.max(after, this.desk.log.end), batch })
        missed = 0
        refused = 0
        this.cut(false)
        if (outcome === 'stored') return this.stored(text, batch, version)
        if (outcome === 'behind' && isFirst) {
          await this.desk.bell.until(() => this.isShut || this.desk.log.end >= version, this.desk.retry * LATE)
          return 'late'
        }
        after = outcome === 'behind' ? version : 0
        if (outcome === 'full') {
          this.desk.onFull()
          await this.rest(this.desk.retry * 2)
        }
        behind += 1
        if (behind > 1) await this.rest(Math.random() * Math.min(behind, 8) * (10 + this.desk.crowd() * 10))
      } catch (failure) {
        missed += 1
        refused = isRefusal(failure) ? refused + 1 : 0
        if (refused >= TRIES && (await this.desk.answers())) {
          this.cut(false)
          return 'refused'
        }
        if (missed > 1) this.cut(true)
        await this.rest(this.desk.retry * Math.min(SLOWEST, 2 ** (missed - 1)) * (0.75 + Math.random() / 2))
      }
    }
    return 'closed'
  }

  private async stored(text: string, batch: string, version: number): Promise<Sending> {
    const { log, bell, onEntry, retry } = this.desk
    if (version === log.end + 1) onEntry(entryOf({ seq: version, batch, data: text }))
    else await bell.until(() => this.isShut || log.end >= version, retry * LATE)
    return log.has(batch) ? 'stored' : this.send(text, batch)
  }

  private rest(time: number): Promise<boolean> {
    return this.desk.bell.until(() => this.isShut, time)
  }

  private cut(isCut: boolean): void {
    if (this.isCut !== isCut) this.desk.onCut(isCut)
    this.isCut = isCut
  }
}
