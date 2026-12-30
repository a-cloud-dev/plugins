import type { Sheet } from './reader.ts'

const GAP = 16
const MOST_PIXELS = 12_000_000
const ZOOMS = [1, 1.25, 1.5, 2, 3]

export type Drawing = { draw(page: number, scale: number): Promise<ImageBitmap | null> }
type Told = (page: number, pages: number) => void
type Drawn = { box: HTMLElement; canvas: HTMLCanvasElement; sheet: Sheet; scale: number }

export class Sheets {
  private drawn: Drawn[] = []
  private drawing: Drawing | null = null
  private turn = 0
  private zoom = 0
  private seen: IntersectionObserver
  private near = new Set<number>()
  private at = 0

  constructor(
    private room: HTMLElement,
    private named: (page: number) => string,
    private told: Told,
  ) {
    this.seen = new IntersectionObserver((entries) => this.look(entries), { root: room, rootMargin: '400px' })
    new ResizeObserver(() => this.lay()).observe(room)
    room.addEventListener('scroll', () => this.tell(), { passive: true })
  }

  show(sheets: Sheet[], drawing: Drawing): void {
    this.clear()
    this.drawing = drawing
    this.drawn = sheets.map((sheet, page) => {
      const box = document.createElement('div')
      const canvas = document.createElement('canvas')
      box.className = 'sheet'
      canvas.setAttribute('role', 'img')
      canvas.setAttribute('aria-label', this.named(page + 1))
      box.append(canvas)
      return { box, canvas, sheet, scale: 0 }
    })
    this.room.append(...this.drawn.map(({ box }) => box))
    this.lay()
    this.drawn.forEach(({ box }) => this.seen.observe(box))
    this.room.scrollTo(0, 0)
    this.tell()
  }

  clear(): void {
    this.turn += 1
    this.seen.disconnect()
    this.near.clear()
    this.drawn.forEach(({ box }) => box.remove())
    this.drawn = []
    this.at = -1
  }

  step(way: number): void {
    const next = this.drawn[Math.min(this.drawn.length - 1, Math.max(0, this.at + way))]
    if (next) this.room.scrollTo({ top: next.box.offsetTop - GAP })
  }

  closer(way: number): void {
    const next = Math.min(ZOOMS.length - 1, Math.max(0, this.zoom + way))
    if (next === this.zoom) return
    const share = this.room.scrollTop / Math.max(1, this.room.scrollHeight)
    this.zoom = next
    this.lay()
    this.room.scrollTop = share * this.room.scrollHeight
  }

  private lay(): void {
    const width = Math.max(120, this.room.clientWidth - 2 * GAP) * (ZOOMS[this.zoom] ?? 1)
    for (const { box, sheet } of this.drawn) {
      box.style.width = `${width}px`
      box.style.height = `${(width * sheet.height) / sheet.width}px`
    }
    for (const page of this.near) void this.paint(page)
  }

  private look(entries: IntersectionObserverEntry[]): void {
    for (const { target, isIntersecting } of entries) {
      const page = this.drawn.findIndex(({ box }) => box === target)
      if (page < 0) continue
      if (isIntersecting) this.near.add(page)
      else this.near.delete(page)
      if (isIntersecting) void this.paint(page)
      else this.empty(page)
    }
  }

  private empty(page: number): void {
    const one = this.drawn[page]
    if (!one) return
    one.scale = 0
    one.canvas.width = 0
  }

  private async paint(page: number): Promise<void> {
    const one = this.drawn[page]
    if (!one) return
    const { sheet, box, canvas } = one
    const most = Math.sqrt(MOST_PIXELS / (sheet.width * sheet.height))
    const scale = Math.min(most, (box.clientWidth / sheet.width) * devicePixelRatio)
    if (Math.abs(scale - one.scale) < 0.01) return
    const { turn } = this
    one.scale = scale
    const picture = await this.drawing?.draw(page, scale)
    if (!picture) return
    if (turn === this.turn && one.scale === scale) {
      canvas.width = picture.width
      canvas.height = picture.height
      canvas.getContext('2d')?.drawImage(picture, 0, 0)
    }
    picture.close()
  }

  private tell(): void {
    const middle = this.room.scrollTop + this.room.clientHeight / 2
    const found = this.drawn.findLastIndex(({ box }) => box.offsetTop <= middle)
    const at = Math.max(0, found)
    if (at === this.at || this.drawn.length === 0) return
    this.at = at
    this.told(at + 1, this.drawn.length)
  }
}
