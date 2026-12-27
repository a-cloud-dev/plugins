type Wish = { page: number; scale: number; region: readonly [number, number, number, number] | null; stamp: number }
type Asked = Wish & { key: string; near: number; draw: (picture: ImageBitmap) => void }
type Draw = (wish: Wish) => Promise<ImageBitmap>

const KEPT_PIXELS = 48_000_000

export const keyOf = ({ page, scale, region, stamp }: Wish): string => `${page}:${scale.toFixed(4)}:${region?.join(',') ?? ''}:${stamp}`

export class Painter {
  private waiting = new Map<string, Asked>()
  private kept = new Map<string, ImageBitmap>()
  private pixels = 0
  private busy = false
  times: number[] = []
  private begun: () => void = () => undefined
  readonly first = new Promise<void>((resolve) => (this.begun = resolve))

  constructor(private picture: Draw) {}

  ask(owner: string, wish: Wish, near: number, draw: (picture: ImageBitmap) => void): void {
    const key = keyOf(wish)
    const held = this.kept.get(key)
    if (held) {
      this.waiting.delete(owner)
      this.kept.delete(key)
      this.kept.set(key, held)
      return draw(held)
    }
    this.waiting.set(owner, { ...wish, key, near, draw })
    void this.next()
  }

  drop(owner: string): void {
    this.waiting.delete(owner)
  }

  clear(): void {
    for (const picture of this.kept.values()) picture.close()
    this.kept.clear()
    this.pixels = 0
  }

  private async next(): Promise<void> {
    if (this.busy) return
    let best: [string, Asked] | null = null
    for (const entry of this.waiting) if (!best || entry[1].near < best[1].near) best = entry
    if (!best) return
    const [owner, asked] = best
    this.waiting.delete(owner)
    this.busy = true
    const start = performance.now()
    try {
      const picture = await this.picture(asked)
      this.times.push(performance.now() - start)
      this.keep(asked.key, picture)
      asked.draw(picture)
      this.begun()
    } catch {
      this.waiting.delete(owner)
    }
    this.busy = false
    void this.next()
  }

  private keep(key: string, picture: ImageBitmap): void {
    this.kept.set(key, picture)
    this.pixels += picture.width * picture.height
    for (const [old, held] of this.kept) {
      if (this.pixels <= KEPT_PIXELS || old === key) break
      this.pixels -= held.width * held.height
      this.kept.delete(old)
      held.close()
    }
  }
}
