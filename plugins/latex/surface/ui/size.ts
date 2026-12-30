import type { SurfaceArea } from '@a-cloud/ui/surface'
import { Store } from '../core/store.ts'

const SIZES = [0.8, 0.9, 1, 1.15, 1.3, 1.5, 1.75]
const PLAIN = 2
const NAME = 'letters'

export const sizeIn = (at: number): number => (SIZES[at] === undefined ? PLAIN : at)

export class Letters {
  private readonly store: SurfaceArea['store']
  private readonly onChange: () => void
  readonly at = new Store(PLAIN)

  constructor({ store }: SurfaceArea, onChange: () => void) {
    this.store = store
    this.onChange = onChange
    void store.get([NAME]).then(([held]) => held?.[0] !== undefined && this.draw(held[0]), () => undefined)
  }

  private draw(at: number): void {
    this.at.set(sizeIn(at))
    document.documentElement.style.setProperty('--letters', String(SIZES[this.at.get()]))
    this.onChange()
  }

  turn(at: number): void {
    this.draw(at)
    void this.store.change({ put: { [NAME]: new Uint8Array([this.at.get()]) } }).catch(() => undefined)
  }
}
