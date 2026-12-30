import type { Cell, Shown } from './types.ts'

export type Held = {
  at: (index: number) => Cell | undefined
  indexOf: (id: number) => number | undefined
  take: (shown: Shown) => boolean
  misses: (from: number, to: number) => boolean
  mark: (ids: ReadonlySet<number>, change: Partial<Cell>) => void
}

export function holding(): Held {
  let cells = new Map<number, Cell>()
  let places = new Map<number, number>()
  let shape = ''
  return {
    at: (index) => cells.get(index),
    indexOf: (id) => places.get(id),
    take: ({ lens, days, start, cells: sent }) => {
      const now = `${lens}:${days.join(',')}`
      const isNew = now !== shape
      if (isNew) {
        cells = new Map()
        places = new Map()
        shape = now
      }
      sent.forEach((cell, at) => {
        cells.set(start + at, cell)
        places.set(cell.id, start + at)
      })
      return isNew
    },
    misses: (from, to) => {
      for (let index = from; index < to; index += 1) if (!cells.has(index)) return true
      return false
    },
    mark: (ids, change) => {
      for (const [index, cell] of cells) if (ids.has(cell.id)) cells.set(index, { ...cell, ...change })
    },
  }
}

export type Asked = { start: number; most: number }

const MOST = 360
const AHEAD = 60

export function aroundSight(from: number, to: number, total: number): Asked {
  const middle = Math.floor((from + to) / 2)
  return { start: Math.max(0, Math.min(middle - MOST / 2, total - MOST)), most: MOST }
}

export const isShort = (to: number, total: number, more: boolean): boolean => more && to > total - AHEAD

export function aheadOf(to: number): Asked {
  const start = Math.max(0, to + AHEAD - MOST)
  return { start, most: to + AHEAD - start }
}

export function calmly<Wish>(pause: number, send: (asked: Wish) => void, now: () => number = () => performance.now()) {
  let last = Number.NEGATIVE_INFINITY
  let waiting: ReturnType<typeof setTimeout> | undefined
  let next: Wish | undefined
  const go = () => {
    waiting = undefined
    if (!next) return
    last = now()
    send(next)
    next = undefined
  }
  return (asked: Wish) => {
    next = asked
    if (waiting !== undefined) return
    const wait = last + pause - now()
    if (wait <= 0) go()
    else waiting = setTimeout(go, wait)
  }
}
