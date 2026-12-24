import type { Params } from '../../core/session.ts'

type Step = readonly [string, Params]

export class Pace {
  private readonly spent = new Map<number, number>()
  private at: number | null = null
  private since: number | null = null

  enter(slide: number | null, now: number): void {
    if (slide === this.at) return
    const held = this.held
    this.stop(now)
    this.at = slide
    if (slide !== null && !held) this.since = now
  }

  get held(): boolean {
    return this.at !== null && this.since === null
  }

  hold(now: number): void {
    if (this.held) this.since = now
    else this.stop(now)
  }

  again(now: number): void {
    if (this.at === null) return
    this.spent.delete(this.at)
    if (this.since !== null) this.since = now
  }

  slide(now: number): number {
    return this.at === null ? 0 : (this.spent.get(this.at) ?? 0) + (this.since === null ? 0 : now - this.since)
  }

  all(now: number): number {
    const others = [...this.spent].filter(([slide]) => slide !== this.at).reduce((sum, [, time]) => sum + time, 0)
    return others + this.slide(now)
  }

  steps(now: number): readonly Step[] {
    this.enter(null, now)
    const steps = [...this.spent].map(([index, time]): Step => ['transition.timing', { index, after: Math.max(1, Math.round(time / 1000)) * 1000 }])
    return steps.length ? [...steps, ['show.setup', { useTimings: true }]] : []
  }

  private stop(now: number): void {
    if (this.at !== null && this.since !== null) this.spent.set(this.at, this.slide(now))
    this.since = null
  }
}

const two = (value: number): string => String(value).padStart(2, '0')

export function shownTime(time: number): string {
  const seconds = Math.max(0, Math.floor(time / 1000))
  const [hours, minutes] = [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60]
  return `${hours ? `${hours}:` : ''}${two(minutes)}:${two(seconds % 60)}`
}
