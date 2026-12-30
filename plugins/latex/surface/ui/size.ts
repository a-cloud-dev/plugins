import type { SurfaceArea } from '@a-cloud/ui/surface'

const SIZES = [0.8, 0.9, 1, 1.15, 1.3, 1.5, 1.75]
const PLAIN = 2
const NAME = 'letters'

export const stepped = (at: number, by: number): number => Math.max(0, Math.min(SIZES.length - 1, at + by))

export class Letters {
  private readonly store: SurfaceArea['store']
  private readonly onChange: () => void
  private at = PLAIN

  constructor({ store }: SurfaceArea, onChange: () => void) {
    this.store = store
    this.onChange = onChange
    void store.get([NAME]).then(([held]) => held?.[0] !== undefined && this.draw(held[0]), () => undefined)
  }

  private draw(at: number): void {
    this.at = stepped(at, 0)
    document.documentElement.style.setProperty('--letters', String(SIZES[this.at]))
    this.onChange()
  }

  turn(by: number): void {
    this.draw(stepped(this.at, by))
    void this.store.change({ put: { [NAME]: new Uint8Array([this.at]) } }).catch(() => undefined)
  }
}
