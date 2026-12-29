import type { Memory } from './memory.ts'

export type Verdict = 'open' | 'closed' | 'unsure'

export class Gate {
  private known: ReadonlySet<string> | null = null
  private seen: ReadonlySet<string> = new Set()
  private waved: ReadonlySet<string> = new Set()

  constructor(
    private readonly memory: Memory,
    private readonly tells: (rooms: string[] | null) => void = () => undefined,
    private readonly doesAsk = true,
  ) {}

  async reads(): Promise<boolean> {
    try {
      this.known = new Set([...(this.known ?? []), ...(await this.memory.sealedRooms())])
      for (const room of this.seen) if (!this.known.has(room)) await this.memory.sawSealed(room)
      this.tells([...this.known, ...this.seen])
      return true
    } catch {
      if (this.known === null) this.tells(this.doesAsk ? null : [...this.seen])
      return this.known !== null
    }
  }

  async saw(room: string): Promise<void> {
    this.seen = new Set([...this.seen, room])
    await this.reads()
  }

  waves(room: string): void {
    this.waved = new Set([...this.waved, room])
  }

  verdict(room: string): Verdict {
    if (this.seen.has(room) || this.known?.has(room)) return 'closed'
    return this.known === null && this.doesAsk && !this.waved.has(room) ? 'unsure' : 'open'
  }

  async lets(room: string): Promise<boolean> {
    if (this.known === null) await this.reads()
    return this.verdict(room) === 'open'
  }
}
