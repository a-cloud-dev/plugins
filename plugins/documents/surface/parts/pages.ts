import type { Corners } from './corners.ts'
import { type Leaf, pdfOf } from './pdf.ts'
import { changed, type Shot, shotOf } from './shot.ts'

export type Trouble = 'unread' | 'full' | 'failed'
export type Work = 'working' | 'saving'

const MOST = 50
const MOST_BYTES = 28 * 1024 * 1024
const SPACE = 2000
const PAINTED = 30

export const isFull = (leaves: readonly Leaf[], next: Leaf): boolean =>
  leaves.length >= MOST || [...leaves, next].reduce((sum, { jpeg }) => sum + jpeg.length + SPACE, 0) > MOST_BYTES

export class Pages {
  shots: readonly Shot[] = []
  chosen = 0
  work: Work | null = null
  trouble: Trouble | null = null
  #last = 0
  readonly #tell: () => void

  constructor(tell: () => void) {
    this.#tell = tell
  }

  get shot(): Shot | undefined {
    return this.shots[this.chosen]
  }

  async #during(work: Work, run: () => Promise<void>): Promise<void> {
    if (this.work) return
    this.work = work
    this.trouble = null
    this.#tell()
    await new Promise((done) => setTimeout(done, PAINTED))
    try {
      await run()
    } catch {
      this.trouble = 'failed'
    }
    this.work = null
    this.#tell()
  }

  add(files: readonly File[]): Promise<void> {
    return this.#during('working', async () => {
      for (const file of files) {
        this.#last += 1
        const shot = await shotOf(this.#last, file).catch(() => null)
        if (!shot) {
          this.trouble = 'unread'
        } else if (isFull(this.shots.map(({ leaf }) => leaf), shot.leaf)) {
          URL.revokeObjectURL(shot.address)
          this.trouble = 'full'
          return
        } else {
          this.shots = [...this.shots, shot]
          this.chosen = this.shots.length - 1
          this.#tell()
        }
      }
    })
  }

  #change(work: (shot: Shot) => Promise<Shot>): Promise<void> {
    return this.#during('working', async () => {
      if (!this.shot) return
      const next = await work(this.shot)
      this.shots = this.shots.map((one) => (one.id === next.id ? next : one))
    })
  }

  turn(): Promise<void> {
    return this.#change((shot) => changed(shot, shot.corners, (shot.turns + 1) % 4))
  }

  cut(corners: Corners): Promise<void> {
    return this.#change((shot) => changed(shot, corners, shot.turns))
  }

  choose(at: number): void {
    this.chosen = at
    this.#tell()
  }

  move(by: number): void {
    const [shot, other] = [this.shot, this.shots[this.chosen + by]]
    if (!shot || !other) return
    this.shots = this.shots.map((one) => (one === shot ? other : one === other ? shot : one))
    this.choose(this.chosen + by)
  }

  remove(): void {
    const { shot } = this
    if (!shot) return
    URL.revokeObjectURL(shot.address)
    this.shots = this.shots.filter((one) => one !== shot)
    this.choose(Math.max(0, Math.min(this.chosen, this.shots.length - 1)))
  }

  save(keep: (pdf: Blob) => Promise<void>): Promise<void> {
    return this.#during('saving', () => keep(new Blob([pdfOf(this.shots.map(({ leaf }) => leaf))], { type: 'application/pdf' })))
  }
}
