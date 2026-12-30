import type { SurfaceArea } from '@a-cloud/ui/surface'
import { isSpelling } from '../editor/spelling.ts'
import { isVim } from '../editor/vim.ts'
import { Store } from '../core/store.ts'

const SIZES = [0.8, 0.9, 1, 1.15, 1.3, 1.5, 1.75]
const PLAIN = 2
const NAME = 'letters'
const WORDS = 'spelling'
const KEYS = 'vim'

export const sizeIn = (at: number): number => (SIZES[at] === undefined ? PLAIN : at)

export class Letters {
  private readonly store: SurfaceArea['store']
  private readonly onChange: () => void
  readonly at = new Store(PLAIN)

  constructor({ store }: SurfaceArea, onChange: () => void) {
    this.store = store
    this.onChange = onChange
    void store.get([NAME, WORDS, KEYS]).then(([held, words, keys]) => {
      if (held?.[0] !== undefined) this.draw(held[0])
      if (words?.[0] !== undefined) isSpelling.set(words[0] === 1)
      if (keys?.[0] !== undefined) isVim.set(keys[0] === 1)
    }, () => undefined)
  }

  private draw(at: number): void {
    this.at.set(sizeIn(at))
    document.documentElement.style.setProperty('--letters', String(SIZES[this.at.get()]))
    this.onChange()
  }

  private flip(name: string, held: Store<boolean>): void {
    held.set(!held.get())
    void this.store.change({ put: { [name]: new Uint8Array([Number(held.get())]) } }).catch(() => undefined)
  }

  readonly spell = (): void => this.flip(WORDS, isSpelling)
  readonly vim = (): void => this.flip(KEYS, isVim)

  turn(at: number): void {
    this.draw(at)
    void this.store.change({ put: { [NAME]: new Uint8Array([this.at.get()]) } }).catch(() => undefined)
  }
}
