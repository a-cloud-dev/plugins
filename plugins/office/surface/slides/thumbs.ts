import type { SlidesSession } from './session.ts'

export type Wanted = { method: 'small' | 'pattern'; args: readonly (number | undefined)[]; stamp: string; width: number }

const CALM_MS = 160
const MOST = 400

const pause = (ms: number) => new Promise<void>((done) => setTimeout(done, ms))

export class Thumbs {
  private held = new Map<string, ImageData>()
  private waiting = new Map<HTMLCanvasElement, Wanted>()
  private shown = new WeakMap<HTMLCanvasElement, string>()
  private busy = false
  private changed = 0

  constructor(private session: SlidesSession) {
    session.onView(() => (this.changed = performance.now()))
  }

  want(canvas: HTMLCanvasElement, wanted: Wanted): () => void {
    const key = this.key(wanted)
    const held = this.held.get(key)
    if (held) this.put(canvas, key, held)
    else if (this.shown.get(canvas) !== key) {
      this.waiting.set(canvas, wanted)
      if (!this.busy) void this.pump()
    }
    return () => void (this.waiting.get(canvas) === wanted && this.waiting.delete(canvas))
  }

  private key({ stamp, width, method }: Wanted): string {
    return `${method}:${stamp}:${width}`
  }

  private put(canvas: HTMLCanvasElement, key: string, picture: ImageData): void {
    canvas.width = picture.width
    canvas.height = picture.height
    canvas.getContext('2d')?.putImageData(picture, 0, 0)
    this.shown.set(canvas, key)
  }

  private async pump(): Promise<void> {
    this.busy = true
    while (this.waiting.size) {
      const calm = performance.now() - this.changed
      if (this.changed && calm < CALM_MS) {
        await pause(CALM_MS - calm)
        continue
      }
      const next = this.waiting.entries().next().value
      if (!next) break
      const [canvas, wanted] = next
      this.waiting.delete(canvas)
      const key = this.key(wanted)
      const picture = this.held.get(key) ?? (await this.session.drawn(wanted.method, wanted.width, ...wanted.args, wanted.width))
      if (!picture) continue
      if (this.held.size > MOST) this.held.delete(this.held.keys().next().value ?? '')
      this.held.set(key, picture)
      this.put(canvas, key, picture)
    }
    this.busy = false
  }
}

const kept = new WeakMap<SlidesSession, Thumbs>()

export function thumbsOf(session: SlidesSession): Thumbs {
  const thumbs = kept.get(session) ?? new Thumbs(session)
  kept.set(session, thumbs)
  return thumbs
}
