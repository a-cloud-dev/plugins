import { icon } from '@a-cloud/ui/surface'
import type { Leaf } from './leaves.ts'
import type { Papers } from './papers.ts'

const SHARPEST = 2

export class Tile {
  readonly element = document.createElement('button')
  readonly #canvas = document.createElement('canvas')
  readonly #frame = document.createElement('span')
  readonly #number = document.createElement('span')
  readonly #papers: Papers
  #leaf: Leaf
  #scale = 0
  #isNear = false

  constructor(leaf: Leaf, papers: Papers) {
    this.#leaf = leaf
    this.#papers = papers
    this.element.className = 'tile'
    this.element.type = 'button'
    this.element.draggable = true
    this.element.dataset['key'] = leaf.key
    this.#frame.className = 'frame'
    this.#number.className = 'number'
    const tick = document.createElement('span')
    tick.className = 'tick'
    tick.append(icon('check'))
    this.#frame.append(this.#canvas)
    this.element.append(this.#frame, this.#number, tick)
  }

  show(leaf: Leaf, { name, number, isChosen, isCurrent }: { name: string; number: string; isChosen: boolean; isCurrent: boolean }): void {
    this.#leaf = leaf
    this.#number.textContent = number
    this.element.setAttribute('aria-label', name)
    this.element.setAttribute('aria-pressed', String(isChosen))
    this.element.tabIndex = isCurrent ? 0 : -1
    this.lay()
  }

  lay(): void {
    const { source, page, turns } = this.#leaf
    const { width, height } = this.#papers.sheet(source, page)
    const [wide, tall] = turns % 2 === 0 ? [width, height] : [height, width]
    const fit = Math.min(this.#frame.clientWidth / wide, this.#frame.clientHeight / tall)
    if (fit === 0) return
    this.#canvas.style.width = `${width * fit}px`
    this.#canvas.style.height = `${height * fit}px`
    this.#canvas.style.rotate = `${turns * 90}deg`
    if (this.#isNear) void this.#paint(fit * Math.min(SHARPEST, devicePixelRatio))
  }

  near(isNear: boolean): void {
    this.#isNear = isNear
    if (isNear) return this.lay()
    this.#scale = 0
    this.#canvas.width = 0
  }

  async #paint(scale: number): Promise<void> {
    if (scale <= this.#scale) return
    this.#scale = scale
    const picture = await this.#papers.draw(this.#leaf.source, this.#leaf.page, scale)
    if (picture && this.#scale === scale) {
      this.#canvas.width = picture.width
      this.#canvas.height = picture.height
      this.#canvas.getContext('2d')?.drawImage(picture, 0, 0)
    }
    picture?.close()
  }
}
