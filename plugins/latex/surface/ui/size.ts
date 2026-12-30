import type { SurfaceArea } from '@a-cloud/ui/surface'
import { isSpelling } from '../editor/spelling.ts'
import { Store } from '../core/store.ts'

const SIZES = [0.8, 0.9, 1, 1.15, 1.3, 1.5, 1.75]
const PLAIN = 2
const NAME = 'letters'
const WORDS = 'spelling'

export const sizeIn = (at: number): number => (SIZES[at] === undefined ? PLAIN : at)

export class Letters {
  private readonly store: SurfaceArea['store']
  private readonly onChange: () => void
  readonly at = new Store(PLAIN)

  constructor({ store }: SurfaceArea, onChange: () => void) {
    this.store = store
    this.onChange = onChange
    void store.get([NAME, WORDS]).then(([held, words]) => {
      if (held?.[0] !== undefined) this.draw(held[0])
      if (words?.[0] !== undefined) isSpelling.set(words[0] === 1)
    }, () => undefined)
  }

  private draw(at: number): void {
    this.at.set(sizeIn(at))
    document.documentElement.style.setProperty('--letters', String(SIZES[this.at.get()]))
    this.onChange()
  }

  spell(): void {
    isSpelling.set(!isSpelling.get())
    void this.store.change({ put: { [WORDS]: new Uint8Array([Number(isSpelling.get())]) } }).catch(() => undefined)
  }

  turn(at: number): void {
    this.draw(at)
    void this.store.change({ put: { [NAME]: new Uint8Array([this.at.get()]) } }).catch(() => undefined)
  }
}
