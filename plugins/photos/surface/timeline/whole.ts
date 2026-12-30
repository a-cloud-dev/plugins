import { smallIn } from './inside.ts'
import { keyOf, type Area, type Cell } from './types.ts'

const MOST_KEPT = 5

export type Whole = { get: (cell: Cell) => Promise<string>; small: (cell: Cell) => Promise<string | undefined>; arrived: () => void }

export const nameOf = ({ id }: Pick<Cell, 'id'>): string => `whole.${id}`

export function wholes(surface: Area): Whole {
  const kept = new Map<string, Promise<string>>()
  const waiting = new Map<string, () => void>()

  const arrived = () => {
    for (const [name, go] of waiting) {
      if (!surface.files.includes(name)) continue
      waiting.delete(name)
      go()
    }
  }
  const named = (name: string) => (surface.files.includes(name) ? Promise.resolve() : new Promise<void>((go) => waiting.set(name, go)))

  const load = async (cell: Cell) => {
    await named(nameOf(cell))
    return URL.createObjectURL(new Blob([await surface.read(nameOf(cell))], { type: cell.media }))
  }
  const forget = () => {
    for (const [key, address] of kept) {
      if (kept.size <= MOST_KEPT) return
      kept.delete(key)
      address.then((found) => URL.revokeObjectURL(found)).catch(() => undefined)
    }
  }

  const small = async (cell: Cell) => {
    const found = await smallIn(await surface.read(nameOf(cell)))
    return found && URL.createObjectURL(found)
  }

  return {
    arrived,
    small,
    get: (cell) => {
      const key = keyOf(cell)
      const found = kept.get(key) ?? load(cell)
      kept.delete(key)
      kept.set(key, found)
      found.catch(() => kept.delete(key))
      forget()
      return found
    },
  }
}
