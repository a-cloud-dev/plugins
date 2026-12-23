import type { Cell, Part, Style } from '../types.ts'

export type Merge = Part['merges'][number]

export type Prepared = {
  part: Part
  cells: ReadonlyMap<number, Cell>
  starts: ReadonlyMap<number, Merge>
  covers: (row: number, col: number) => Merge | null
  styleOf: (cell: Cell) => Style
}

const PLAIN = { font: 'Calibri', size: 11 } as Style

export const keyOf = (row: number, col: number): number => row * 16_384 + col

const known = new WeakMap<Part, Prepared>()

export function prepare(part: Part): Prepared {
  const held = known.get(part)
  if (held) return held
  const cells = new Map(part.cells.map((cell) => [keyOf(cell[0], cell[1]), cell]))
  const starts = new Map(part.merges.map((merge) => [keyOf(merge[0], merge[1]), merge]))
  const covers = (row: number, col: number): Merge | null => {
    if (part.merges.length === 0) return null
    return part.merges.find(([top, left, bottom, right]) => row >= top && row <= bottom && col >= left && col <= right) ?? null
  }
  const made: Prepared = { part, cells, starts, covers, styleOf: (cell) => part.styles[cell[3]] ?? PLAIN }
  known.set(part, made)
  return made
}
