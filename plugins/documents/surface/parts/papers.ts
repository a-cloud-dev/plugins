import type { Pixels } from './corners.ts'
import { Reader, type Sheet, type Trouble } from './reader.ts'

type Asked = { source: number; page: number; scale: number; done: (picture: ImageBitmap | null) => void }
type Held = { bytes: ArrayBuffer; sheets: Sheet[] }

export class Papers {
  readonly #reader: Reader
  readonly #held = new Map<number, Held>()
  #line: Promise<unknown> = Promise.resolve()
  #waiting: Asked[] = []
  #open: number | null = null

  constructor(assets: string) {
    this.#reader = new Reader(assets)
  }

  #next<T>(work: () => Promise<T>): Promise<T> {
    const done = this.#line.then(work)
    this.#line = done.catch(() => undefined)
    return done
  }

  add(source: number, bytes: ArrayBuffer): Promise<Sheet[] | Trouble> {
    return this.#next(async () => {
      this.#open = null
      const sheets = await this.#reader.open(bytes)
      if (typeof sheets === 'string') return sheets
      this.#held.set(source, { bytes, sheets })
      this.#open = source
      return sheets
    })
  }

  sheet(source: number, page: number): Sheet {
    return this.#held.get(source)?.sheets[page] ?? { width: 1, height: 1 }
  }

  draw(source: number, page: number, scale: number): Promise<ImageBitmap | null> {
    const drawn = new Promise<ImageBitmap | null>((done) => this.#waiting.push({ source, page, scale, done }))
    void this.#next(() => this.#drawNext())
    return drawn
  }

  async #drawNext(): Promise<void> {
    const at = Math.max(0, this.#waiting.findIndex(({ source }) => source === this.#open))
    const [asked] = this.#waiting.splice(at, 1)
    if (!asked) return
    const { source, page, scale, done } = asked
    const held = this.#held.get(source)
    if (held && this.#open !== source) {
      this.#open = null
      if (typeof (await this.#reader.open(held.bytes)) !== 'string') this.#open = source
    }
    done(this.#open === source ? await this.#reader.draw(page, scale).catch(() => null) : null)
  }

  async pixels(source: number, page: number, longest: number): Promise<Pixels | null> {
    const { width, height } = this.sheet(source, page)
    const picture = await this.draw(source, page, longest / Math.max(width, height))
    if (!picture) return null
    const canvas = new OffscreenCanvas(picture.width, picture.height)
    const pen = canvas.getContext('2d', { willReadFrequently: true })
    pen?.drawImage(picture, 0, 0)
    picture.close()
    return pen?.getImageData(0, 0, canvas.width, canvas.height) ?? null
  }
}
