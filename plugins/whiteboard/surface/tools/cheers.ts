import { Store } from '../core/store.ts'
import type { Stage } from '../draw/stage.ts'
import { toScreen } from '../draw/view.ts'
import type { Point } from '../model/geometry.ts'

export type Cheer = { readonly nth: number; readonly sign: string; readonly name: string; readonly x: number; readonly y: number }

const LASTS_MS = 3000
const MOST = 30
const LONGEST = 32
const EDGE = 60

export const isSign = (text: unknown): text is string => typeof text === 'string' && text.length <= LONGEST && /^(\p{Extended_Pictographic}|\p{Regional_Indicator}|[0-9#*]\uFE0F?\u20E3)/u.test(text) && !/[\p{L}<>\s]/u.test(text)

const kept = (value: number, most: number): number => Math.max(EDGE, Math.min(most - EDGE, value))

export class Cheers {
  readonly store = new Store<{ readonly all: readonly Cheer[] }>({ all: [] })
  private count = 0

  constructor(private stage: Stage) {}

  show(name: string, sign: string, at: Point): void {
    const { x, y } = toScreen(at, this.stage.view)
    this.count += 1
    const one: Cheer = { nth: this.count, sign, name, x: kept(x, this.stage.w), y: kept(y, this.stage.h) }
    this.store.set({ all: [...this.store.get().all, one].slice(-MOST) })
    setTimeout(() => this.store.set({ all: this.store.get().all.filter(({ nth }) => nth !== one.nth) }), LASTS_MS)
  }
}
