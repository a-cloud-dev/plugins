import { thumbHashToDataURL } from 'thumbhash'
import { keyOf, type Area, type Cell } from './types.ts'

const AT_ONCE = 8
const MOST_KEPT = 1500

export function glanceOf({ glance }: Cell): string | undefined {
  const bytes = glance.match(/../g)?.map((pair) => Number.parseInt(pair, 16))
  return bytes && bytes.length > 4 ? thumbHashToDataURL(new Uint8Array(bytes)) : undefined
}

export type Pictures = {
  address: (cell: Cell) => string | undefined
  want: (cells: readonly Cell[]) => void
}

export function picturing(surface: Area, onLoad: (cell: Cell) => void): Pictures {
  const kept = new Map<string, string>()
  const failed = new Set<string>()
  const loading = new Set<string>()
  let wanted: Cell[] = []
  let busy = 0

  const keep = (key: string, bytes: ArrayBuffer) => {
    kept.set(key, URL.createObjectURL(new Blob([bytes], { type: 'image/webp' })))
    for (const [old, address] of kept) {
      if (kept.size <= MOST_KEPT) return
      kept.delete(old)
      URL.revokeObjectURL(address)
    }
  }

  const load = async (cell: Cell) => {
    busy += 1
    loading.add(keyOf(cell))
    try {
      keep(keyOf(cell), await surface.read(String(cell.id)))
    } catch {
      failed.add(keyOf(cell))
    } finally {
      busy -= 1
      loading.delete(keyOf(cell))
      onLoad(cell)
      pump()
    }
  }

  const pump = () => {
    while (busy < AT_ONCE) {
      const cell = wanted.shift()
      if (!cell) return
      void load(cell)
    }
  }

  return {
    address: (cell) => {
      const key = keyOf(cell)
      const found = kept.get(key)
      if (found !== undefined) {
        kept.delete(key)
        kept.set(key, found)
      }
      return found
    },
    want: (cells) => {
      const named = new Set(surface.files)
      wanted = cells.filter((cell) => named.has(String(cell.id)) && ![kept, failed, loading].some((known) => known.has(keyOf(cell))))
      pump()
    },
  }
}
