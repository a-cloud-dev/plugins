const HOUR_MS = 3_600_000
const FREE = 16
const MOST = 34
const FREE_BYTES = 80 * 1024 * 1024
const MOST_BYTES = 220 * 1024 * 1024

export class Pace {
  private sent: { at: number; bytes: number }[] = []

  add(bytes: number, now: number): void {
    this.sent.push({ at: now, bytes })
  }

  wait(now: number): number {
    this.sent = this.sent.filter(({ at }) => now - at < HOUR_MS)
    const [oldest] = this.sent
    const bytes = this.sent.reduce((sum, one) => sum + one.bytes, 0)
    if (!oldest || (this.sent.length < FREE && bytes < FREE_BYTES)) return 0
    const last = this.sent.at(-1) ?? oldest
    const left = Math.min(MOST - this.sent.length, Math.floor((MOST_BYTES - bytes) / Math.max(1, last.bytes)))
    const free = oldest.at + HOUR_MS - now
    return left <= 0 ? free : Math.max(0, last.at + free / (left + 1) - now)
  }
}
