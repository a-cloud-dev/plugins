import type { Lens } from './lens.ts'
import type { SlidesSession } from './session.ts'
import type { View } from './types.ts'

type Sight = { lens: Lens; x: number; y: number; width: number; height: number }

const sceneOf = ({ target, slide, slides, text, revision }: View): string => `${JSON.stringify(target)}:${slide}:${target.kind === 'slides' ? slides[slide]?.stamp : revision}:${text?.shape ?? ''}`

export class Painter {
  private canvas: HTMLCanvasElement | null = null
  private sight: Sight | null = null
  private drawn: Sight | null = null
  private wanted = ''
  private done = ''
  private busy = false

  constructor(private session: SlidesSession) {
    session.onView(() => this.look())
  }

  attach(canvas: HTMLCanvasElement | null): void {
    this.canvas = canvas
    this.done = ''
    this.look()
  }

  look(sight: Sight | null = this.sight): void {
    this.sight = sight
    if (!sight || !this.canvas) return
    const { lens, x, y, width, height } = sight
    this.wanted = `${sceneOf(this.session.store.get().view)}|${lens.scale}|${lens.left - x}|${lens.top - y}|${width}x${height}|${devicePixelRatio}`
    this.follow()
    if (!this.busy) void this.pump()
  }

  private follow(): void {
    if (!this.canvas || !this.drawn || !this.sight) return
    const { drawn, sight } = this
    const grown = sight.lens.scale / drawn.lens.scale
    const left = sight.lens.left - sight.x - (drawn.lens.left - drawn.x) * grown
    const top = sight.lens.top - sight.y - (drawn.lens.top - drawn.y) * grown
    this.canvas.style.transform = grown === 1 && !left && !top ? '' : `translate(${left}px, ${top}px) scale(${grown})`
  }

  private async pump(): Promise<void> {
    this.busy = true
    while (this.wanted !== this.done && this.sight && this.canvas) {
      const { wanted, sight, canvas } = this
      const { lens, x, y } = sight
      const ratio = devicePixelRatio
      const [width, height] = [Math.round(sight.width * ratio), Math.round(sight.height * ratio)]
      if (!width || !height) break
      const picture = await this.session.drawn('stage', width, lens.scale * ratio, (x - lens.left) * ratio, (y - lens.top) * ratio, width, height)
      this.done = wanted
      if (!picture || canvas !== this.canvas) continue
      if (canvas.width !== width || canvas.height !== height) {
        canvas.width = width
        canvas.height = height
        canvas.style.width = `${sight.width}px`
        canvas.style.height = `${sight.height}px`
      }
      canvas.getContext('2d')?.putImageData(picture, 0, 0)
      this.drawn = sight
      this.follow()
    }
    this.busy = false
  }
}
