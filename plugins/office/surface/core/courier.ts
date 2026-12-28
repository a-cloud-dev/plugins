import type { LiveHandlers, LiveRoom, LiveSent } from '@a-cloud/ui/surface'
import type { Bell } from './bell.ts'
import { markText, piecesOf, type Log, type Mark } from './log.ts'
import type { Joining } from './roles.ts'

const AGAIN_MS = 2000
const LATE_MS = 8000
const JOIN_MS = 5000
const JOINS = 6
const HUSH_MS = 2000
const SLOW_MS = 350

export const WAIT = 'wait'

export class Courier {
  room: LiveRoom | null = null
  onSend: () => void = () => undefined
  private left = false
  private isShut = false
  private trimming = 0
  private calm = 0
  private refused = 0
  private isCut = false

  constructor(
    private log: Log,
    private bell: Bell,
    private name: () => string,
    private onCut: (isCut: boolean) => void,
  ) {}

  async enter(join: Joining, handlers: LiveHandlers, entered: () => void): Promise<void> {
    let isAnswered = false
    const onSnapshot: LiveHandlers['onSnapshot'] = (state) => {
      isAnswered = true
      handlers.onSnapshot?.(state)
      this.bell.ring()
    }
    const onClosed: LiveHandlers['onClosed'] = (reason) => {
      this.isShut = true
      handlers.onClosed?.(reason)
      this.bell.ring()
    }
    for (let tries = 0; tries < JOINS && !isAnswered && !this.left; tries += 1) {
      this.room = await join({ ...handlers, onSnapshot, onClosed })
      entered()
      await this.bell.until(() => isAnswered || this.left, JOIN_MS)
    }
  }

  mark(mark: Mark, after = this.log.end): Promise<number | null> {
    return this.told(markText(mark), after, this.name())
  }

  hush(): void {
    this.calm = Date.now() + HUSH_MS
  }

  async step(text: string, after: number): Promise<number | null> {
    if (await this.isPassed(after)) return null
    const id = this.name()
    let at = after
    for (const [number, piece] of piecesOf(id, text).entries()) {
      const version = await this.told(piece, at, `${id}.${number}`)
      if (version === null) return null
      at = version
    }
    return at
  }

  last(text: string | null): void {
    const more = text === null ? [] : piecesOf(this.name(), text)
    void this.room?.last(more).catch(() => undefined)
  }

  signal(what: string): void {
    void this.room?.signal(what).catch(() => undefined)
  }

  trim(mark: Mark): void {
    if (!this.room || !this.log.isLoose || this.log.broken || mark.upto <= Math.max(this.log.kept, this.trimming)) return
    this.trimming = mark.upto
    this.room.snapshot(mark.upto, markText(mark)).then(
      () => this.log.forget(mark.upto),
      () => (this.trimming = 0),
    )
  }

  leave(): void {
    this.left = true
    void this.room?.leave().catch(() => undefined)
    this.room = null
  }

  private async isPassed(after: number): Promise<boolean> {
    const isPassed = await this.bell.until(() => this.log.end > after, this.calm - Date.now())
    this.calm = 0
    return isPassed
  }

  private ask(took: number): void {
    this.refused += 1
    if (this.refused > 1 || took > SLOW_MS) this.signal(WAIT)
  }

  private async told(text: string, after: number, batch: string): Promise<number | null> {
    const start = Date.now()
    const { outcome, version } = await this.sent(text, after, batch)
    if (outcome === 'full') throw new Error('the room is full')
    if (outcome === 'behind') {
      this.ask(Date.now() - start)
      await this.bell.until(() => this.log.end >= version, LATE_MS)
      return null
    }
    this.refused = 0
    this.log.take([{ seq: version, data: text }])
    return version
  }

  private cut(isCut: boolean): void {
    if (this.isCut !== isCut) this.onCut(isCut)
    this.isCut = isCut
  }

  private async sent(text: string, after: number, batch: string): Promise<LiveSent> {
    for (;;) {
      if (!this.room || this.isShut) throw new Error('the room is closed')
      try {
        const answer = this.room.send([text], { after, batch })
        this.onSend()
        const sent = await answer
        this.cut(false)
        return sent
      } catch {
        this.cut(true)
        await this.bell.until(() => this.room === null || this.isShut, AGAIN_MS)
      }
    }
  }
}
