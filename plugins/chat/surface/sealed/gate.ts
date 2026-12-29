import type { Memory } from './memory.ts'

export type Verdict = 'open' | 'closed' | 'unsure'

export class Gate {
  private known: ReadonlySet<string> | null = null
  private seen: ReadonlySet<string> = new Set()
  private isWaved = false

  constructor(
    private readonly memory: Memory,
    private readonly tells: (rooms: string[]) => void = () => undefined,
  ) {}

  async reads(): Promise<boolean> {
    try {
      this.known = new Set([...(this.known ?? []), ...(await this.memory.sealedRooms())])
      for (const room of this.seen) if (!this.known.has(room)) await this.memory.sawSealed(room)
      this.tells([...this.known, ...this.seen])
      return true
    } catch {
      return this.known !== null
    }
  }

  async saw(room: string): Promise<void> {
    this.seen = new Set([...this.seen, room])
    await this.reads()
  }

  waves(): void {
    this.isWaved = true
  }

  verdict(room: string): Verdict {
    if (this.seen.has(room) || this.known?.has(room)) return 'closed'
    return this.known === null && !this.isWaved ? 'unsure' : 'open'
  }

  async lets(room: string, isPair: boolean): Promise<boolean> {
    if (this.known === null) await this.reads()
    const verdict = this.verdict(room)
    return verdict === 'open' || (verdict === 'unsure' && !isPair)
  }
}
