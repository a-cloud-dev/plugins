import type { Engine } from '../../../../kit/shared/surface/engine.ts'
import type { View } from './session.ts'

type Span = { top: number; bottom: number }
type Sheet = { page: number; top: number; canvas: HTMLCanvasElement; waiting: Span[] }

const STRIP = 512
const POINTS_PER_INCH = 72

export const cssScale = (zoom: number): number => (zoom * 96) / POINTS_PER_INCH

export function added(spans: readonly Span[], span: Span): Span[] {
  const apart = spans.filter((other) => other.bottom < span.top || other.top > span.bottom)
  const joined = spans.filter((other) => !apart.includes(other))
  const top = Math.min(span.top, ...joined.map((other) => other.top))
  const bottom = Math.max(span.bottom, ...joined.map((other) => other.bottom))
  return [...apart, { top, bottom }].sort((one, other) => one.top - other.top)
}

export function taken(spans: readonly Span[], seen: Span): { strip: Span; rest: Span[] } | null {
  const visible = spans.find((span) => span.bottom > seen.top && span.top < seen.bottom)
  const inside = visible ?? spans[0]
  if (!inside) return null
  const start = visible ? Math.max(inside.top, Math.floor(seen.top)) : inside.top
  const strip = { top: start, bottom: Math.min(start + STRIP, inside.bottom) }
  const rest = spans.filter((span) => span !== inside)
  if (inside.top < strip.top) rest.push({ top: inside.top, bottom: strip.top })
  if (inside.bottom > strip.bottom) rest.push({ top: strip.bottom, bottom: inside.bottom })
  return { strip, rest }
}

export class Painter {
  private sheets = new Set<Sheet>()
  private busy = false
  private turn = 0

  constructor(
    private engine: Engine,
    private seen: (page: number) => Span,
  ) {}

  scale = 1
  dark = false

  rescale(scale: number, dark: boolean): void {
    this.scale = scale
    this.dark = dark
    this.turn += 1
  }

  attach(page: number, top: number, canvas: HTMLCanvasElement): () => void {
    const sheet = { page, top, canvas, waiting: [{ top: 0, bottom: canvas.height }] }
    this.sheets.add(sheet)
    void this.pump()
    return () => void this.sheets.delete(sheet)
  }

  changed({ changed }: View): void {
    for (const sheet of this.sheets) {
      const { page, top: from, canvas } = sheet
      if (changed === null) sheet.waiting = [{ top: 0, bottom: canvas.height }]
      for (const [at, top, bottom] of changed ?? []) {
        if (at !== page) continue
        const span = { top: Math.max(0, Math.floor(top * this.scale) - from), bottom: Math.min(canvas.height, Math.ceil(bottom * this.scale) - from) }
        if (span.bottom > span.top) sheet.waiting = added(sheet.waiting, span)
      }
    }
    void this.pump()
  }

  private window({ page, top }: Sheet): Span {
    const seen = this.seen(page)
    return { top: seen.top - top, bottom: seen.bottom - top }
  }

  private pick(): Sheet | null {
    const waiting = [...this.sheets].filter((sheet) => sheet.waiting.length > 0)
    const shown = waiting.find((sheet) => {
      const seen = this.window(sheet)
      return sheet.waiting.some((span) => span.bottom > seen.top && span.top < seen.bottom)
    })
    return shown ?? waiting[0] ?? null
  }

  private async pump(): Promise<void> {
    if (this.busy) return
    this.busy = true
    try {
      for (let next = this.pick(); next; next = this.pick()) await this.paint(next)
    } catch {
      this.sheets.clear()
    } finally {
      this.busy = false
    }
  }

  private async paint(sheet: Sheet): Promise<void> {
    const cut = taken(sheet.waiting, this.window(sheet))
    if (!cut) return
    sheet.waiting = cut.rest
    const { canvas, page } = sheet
    const { top, bottom } = cut.strip
    const { scale, turn } = this
    const height = bottom - top
    const area = new Float32Array([0, (sheet.top + top) / scale, canvas.width / scale, height / scale])
    const pixels = await this.engine.call<Uint8Array<ArrayBuffer>>('paint', page, area, new Uint32Array([canvas.width, height]), this.dark)
    if (this.turn !== turn || !this.sheets.has(sheet) || pixels.length !== canvas.width * height * 4) return
    canvas.getContext('2d')?.putImageData(new ImageData(new Uint8ClampedArray(pixels.buffer), canvas.width, height), 0, top)
  }
}
