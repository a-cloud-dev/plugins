const HOUR_MS = 60 * 60 * 1000
const MOST_AN_HOUR = 5 * 1024 ** 3
const AT_FULL_PACE = MOST_AN_HOUR / 2
const LIGHT = 1_000_000
const LIGHT_PAUSE_MS = 500
const SHORTEST_PAUSE_MS = 2000
const LONGEST_PAUSE_MS = 30_000
const LONGEST_SPREAD_MS = 5 * 60 * 1000
const SHARE = 5

type Taken = { at: number; size: number }
export type Save = { began: number; ended: number; size: number; kept: number; isTaken: boolean }

export class Pace {
  private taken: readonly Taken[] = []

  after({ began, ended, size, kept, isTaken }: Save): number {
    const known = isTaken ? [...this.taken, { at: ended, size }] : this.taken
    this.taken = known.filter(({ at }) => at > ended - HOUR_MS)
    const isLight = kept > 0 && size - kept <= LIGHT
    const pause = isLight ? LIGHT_PAUSE_MS : Math.max(SHORTEST_PAUSE_MS, Math.min((SHARE - 1) * (ended - began), LONGEST_PAUSE_MS))
    return ended + Math.max(pause, this.spread(ended, size))
  }

  private spread(now: number, size: number): number {
    const used = this.taken.reduce((sum, one) => sum + one.size, 0)
    const [oldest] = this.taken
    if (!oldest || used <= AT_FULL_PACE) return 0
    const left = oldest.at + HOUR_MS - now
    return Math.min(LONGEST_SPREAD_MS, left * Math.min(1, size / Math.max(1, MOST_AN_HOUR - used)))
  }
}
