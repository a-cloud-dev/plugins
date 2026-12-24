import type { LiveHandlers, LiveRoom, LiveSent } from '@a-cloud/ui/surface'
import type { Bell } from './bell.ts'
import { markText, piecesOf, type Log, type Mark } from './log.ts'
import type { Joining } from './roles.ts'

const AGAIN_MS = 2000
const LATE_MS = 8000
const JOIN_MS = 5000
const JOINS = 6
const MANY = 100
const HEAVY = 1_000_000

export class Courier {
  room: LiveRoom | null = null
  private left = false
  private trimmed = 0

  constructor(
    private log: Log,
    private bell: Bell,
    private name: () => string,
  ) {}

  async enter(join: Joining, handlers: LiveHandlers, entered: () => void): Promise<void> {
    let isAnswered = false
    const onSnapshot: LiveHandlers['onSnapshot'] = (state) => {
      isAnswered = true
      handlers.onSnapshot?.(state)
      this.bell.ring()
    }
    for (let tries = 0; tries < JOINS && !isAnswered && !this.left; tries += 1) {
      this.room = await join({ ...handlers, onSnapshot })
      entered()
      await this.bell.until(() => isAnswered || this.left, JOIN_MS)
    }
  }

  async mark(mark: Mark, after = this.log.end): Promise<boolean> {
    return (await this.told(markText(mark), after, this.name())) !== null
  }

  async step(text: string, after: number): Promise<number | null> {
    const id = this.name()
    let at = after
    for (const [number, piece] of piecesOf(id, text).entries()) {
      const version = await this.told(piece, at, `${id}.${number}`)
      if (version === null) return null
      at = version
    }
    return at
  }

  signal(what: string): void {
    void this.room?.signal(what).catch(() => undefined)
  }

  async trim(mark: Mark): Promise<void> {
    if (mark.upto - this.trimmed < MANY && this.log.bytes < HEAVY) return
    this.trimmed = mark.upto
    await this.room?.snapshot(mark.upto, markText(mark)).catch(() => undefined)
    this.log.forget(mark.upto)
  }

  leave(): void {
    this.left = true
    void this.room?.leave().catch(() => undefined)
    this.room = null
  }

  private async told(text: string, after: number, batch: string): Promise<number | null> {
    const { outcome, version } = await this.sent(text, after, batch)
    if (outcome === 'full') throw new Error('the room is full')
    if (outcome === 'behind') {
      await this.bell.until(() => this.log.end >= version, LATE_MS)
      return null
    }
    this.log.take([{ seq: version, data: text }])
    return version
  }

  private async sent(text: string, after: number, batch: string): Promise<LiveSent> {
    for (;;) {
      if (!this.room) throw new Error('the room is closed')
      try {
        return await this.room.send([text], { after, batch })
      } catch {
        await this.bell.until(() => this.room === null, AGAIN_MS)
      }
    }
  }
}
