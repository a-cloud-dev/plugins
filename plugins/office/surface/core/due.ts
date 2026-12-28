import type { Mark } from './log.ts'

const LATE_MS = 15_000

export class Due {
  filed = 0
  isLate = false
  private last = 0
  private timer: ReturnType<typeof setTimeout> | null = null

  constructor(private late: () => void) {}

  get isBehind(): boolean {
    return this.last > this.filed
  }

  mark(v: string, seq: number): Mark {
    return { v, upto: this.isBehind ? this.filed : seq }
  }

  begin(seq: number): number {
    this.last = seq
    this.kept(seq)
    return seq
  }

  stepped(seq: number): number {
    this.last = seq
    if (this.isBehind) this.timer ??= setTimeout(() => this.ring(), LATE_MS)
    return seq
  }

  kept(upto: number): void {
    this.filed = upto
    this.rest()
    this.stepped(this.last)
  }

  rest(): void {
    if (this.timer) clearTimeout(this.timer)
    this.timer = null
    this.isLate = false
  }

  private ring(): void {
    this.isLate = true
    this.late()
  }
}
