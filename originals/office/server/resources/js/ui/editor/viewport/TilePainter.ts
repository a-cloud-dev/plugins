import { frame } from '@/ui/timers'
import type { EngineSession } from '../engine/session'
import type { Raster } from '../engine/types'

export type Surface = { paint: (raster: Raster) => void }

export type StripJob = { page: number; y: number; w: number; h: number; scale: number }

type Entry = { job: StripJob; surface: Surface }

type Schedule = (run: () => void) => () => void

export type Focus = { page: number; y: number } | null

const surfaces = new WeakMap<HTMLCanvasElement, Surface>()

export function canvasSurface(canvas: HTMLCanvasElement): Surface {
  const known = surfaces.get(canvas)
  if (known) return known
  const surface: Surface = {
    paint: (raster) => {
      if (canvas.width !== raster.width) canvas.width = raster.width
      if (canvas.height !== raster.height) canvas.height = raster.height
      canvas.getContext('2d')?.putImageData(new ImageData(raster.rgba, raster.width, raster.height), 0, 0)
    },
  }
  surfaces.set(canvas, surface)
  return surface
}

export class TilePainter {
  private entries = new Map<string, Entry>()
  private painted = new WeakMap<Surface, string>()
  private marks: { page: number; epoch: number }[] = []
  private epoch = 0
  private running: Promise<void> | null = null
  private cancel: (() => void) | null = null
  private focus: Focus = null
  paintedCount = 0

  constructor(private session: EngineSession, private schedule: Schedule = (run) => frame(run)) {}

  attach(key: string, job: StripJob, surface: Surface): () => void {
    this.entries.set(key, { job, surface })
    this.request()
    return () => {
      if (this.entries.get(key)?.surface === surface) this.entries.delete(key)
    }
  }

  invalidate(caret: { page: number; top: number; height: number } | null): void {
    this.focus = caret ? { page: caret.page, y: caret.top + caret.height / 2 } : null
    const from = this.session.takeDirty()
    if (from !== null) this.mark(from)
    this.request()
  }

  private mark(page: number): void {
    this.epoch += 1
    this.marks = [...this.marks.filter((known) => known.page < page), { page, epoch: this.epoch }]
  }

  private epochOf(page: number): number {
    let found = 0
    for (const mark of this.marks) if (mark.page <= page) found = mark.epoch
    return found
  }

  async flush(): Promise<void> {
    this.cancel?.()
    this.cancel = null
    await this.run()
  }

  private stamp(job: StripJob): string {
    return `${this.epochOf(job.page)}:${job.scale}:${job.w}:${job.h}:${job.y}`
  }

  private stale(): [string, Entry][] {
    const found = [...this.entries].filter(([, entry]) => this.painted.get(entry.surface) !== this.stamp(entry.job))
    const focus = this.focus
    const distance = ([, entry]: [string, Entry]) => (focus && entry.job.page === focus.page ? Math.abs(entry.job.y + entry.job.h / 2 - focus.y) : 1e6 + entry.job.page * 1e4 + entry.job.y)
    return found.sort((a, b) => distance(a) - distance(b))
  }

  private request(): void {
    if (this.cancel) return
    let fired = false
    const cancel = this.schedule(() => {
      fired = true
      this.cancel = null
      void this.run()
    })
    this.cancel = fired ? null : cancel
  }

  private async run(): Promise<void> {
    if (this.running) return this.running
    this.running = this.drain().finally(() => {
      this.running = null
    })
    return this.running
  }

  private async drain(): Promise<void> {
    for (let next = this.stale()[0]; next; next = this.stale()[0]) {
      const [, entry] = next
      const { job } = entry
      const stamp = this.stamp(job)
      const raster = await this.session.tile({ page: job.page, x: 0, y: job.y, w: job.w, h: job.h, scale: job.scale })
      entry.surface.paint(raster)
      this.painted.set(entry.surface, stamp)
      this.paintedCount += 1
    }
  }
}
