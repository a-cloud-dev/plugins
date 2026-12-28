export type Kind = 'column' | 'row' | 'scale' | 'whole' | 'addRow' | 'addColumn' | 'takeColumn' | 'takeRow'
export type Grip = readonly [x: number, y: number, width: number, height: number, kind: Kind, line: number, table: number]
export type Lined = { cols: readonly number[]; rows: readonly (readonly [row: number, top: number, bottom: number])[]; rtl: boolean; deep: number }
export type Grid = { tables: readonly Lined[]; grips: readonly Grip[] }
export type Stroke = { x: number; y: number; width: number; height: number }
export type Plus = { x: number; y: number; line: Stroke }

const NARROWEST = 6
const LOWEST = 4
const PLUS_OUT = 8

const holds = ([left, top, width, height]: Grip, x: number, y: number, more: number): boolean => x >= left - more && x <= left + width + more && y >= top - more && y <= top + height + more

const tableOf = (grid: Grid, grip: Grip): Lined | undefined => grid.tables[grip[6]]
const rowOf = (table: Lined | undefined, line: number) => table?.rows.find(([row]) => row === line)

function distance(grid: Grid, grip: Grip, x: number, y: number): number {
  const table = tableOf(grid, grip)
  if (grip[4] === 'column') return Math.abs(x - (table?.cols[grip[5]] ?? Infinity))
  if (grip[4] === 'row') return Math.abs(y - (rowOf(table, grip[5])?.[2] ?? Infinity))
  return grip[4] === 'scale' ? 0 : Infinity
}

export function gripAt(grid: Grid, kinds: ReadonlySet<Kind>, x: number, y: number, more = 0): Grip | null {
  const near = grid.grips.filter((grip) => kinds.has(grip[4]) && holds(grip, x, y, more))
  const ranked = near.map((grip) => ({ grip, away: distance(grid, grip, x, y), deep: tableOf(grid, grip)?.deep ?? 0 }))
  return ranked.toSorted((one, other) => (one.away === other.away ? other.deep - one.deep : one.away - other.away))[0]?.grip ?? null
}

const middleOf = ([left, top, width, height]: Grip): readonly [x: number, y: number] => [left + width / 2, top + height / 2]

export function cornerAt(grid: Grid, x: number, y: number): Grip | null {
  const near = grid.grips.filter((grip) => {
    const [left, top, width] = grip
    const table = tableOf(grid, grip)
    const [first = left, last = left] = [table?.cols[0], table?.cols.at(-1)]
    const isBeside = x >= Math.min(left, first) && x <= Math.max(left + width, last)
    return grip[4] === 'whole' && isBeside && y >= top && y <= (table?.rows.at(-1)?.[2] ?? top)
  })
  return near.toSorted((one, other) => (tableOf(grid, other)?.deep ?? 0) - (tableOf(grid, one)?.deep ?? 0))[0] ?? null
}

export const sameGrip = (grid: Grid, [, , , , kind, line, table]: Grip): Grip | null => grid.grips.find((grip) => grip[4] === kind && grip[5] === line && grip[6] === table) ?? null

export function plusAt(grid: Grid, grip: Grip): Plus | null {
  const table = tableOf(grid, grip)
  const [first, last] = [table?.rows[0], table?.rows.at(-1)]
  if (!table || !first || !last) return null
  const [, , , , kind, line] = grip
  const [left = 0, right = 0] = [table.cols[0], table.cols.at(-1)]
  if (kind === 'addColumn') {
    const x = table.cols[table.rtl ? table.cols.length - 1 - line : line]
    return x === undefined ? null : { x, y: first[1] - PLUS_OUT, line: { x, y: first[1], width: 0, height: last[2] - first[1] } }
  }
  const y = rowOf(table, line - 1)?.[2] ?? rowOf(table, line)?.[1]
  return kind !== 'addRow' || y === undefined ? null : { x: left - PLUS_OUT, y, line: { x: left, y, width: right - left, height: 0 } }
}

export function startOf(grid: Grid, grip: Grip, y: number, x: number): readonly [x: number, y: number] {
  const table = tableOf(grid, grip)
  if (grip[4] !== 'column' && grip[4] !== 'row') return middleOf(grip)
  if (grip[4] === 'column') return [table?.cols[grip[5]] ?? x, Math.min(Math.max(y, grip[1]), grip[1] + grip[3])]
  const isInside = x > grip[0] && x < grip[0] + grip[2]
  const [before = x, last = x] = table?.cols.slice(-2) ?? []
  return [isInside ? x : (before + last) / 2, rowOf(table, grip[5])?.[2] ?? y]
}

export function strokeAt(grid: Grid, grip: Grip, dx: number, dy: number, isAlone: boolean): Stroke | null {
  const table = tableOf(grid, grip)
  const [first, last] = [table?.rows[0], table?.rows.at(-1)]
  const [, , , , kind, line] = grip
  if (!table || !first || !last) return null
  const [left = 0, right = 0] = [table.cols[0], table.cols.at(-1)]
  if (kind === 'column') {
    const [before = -Infinity, at = 0, after = Infinity] = [table.cols[line - 1], table.cols[line], isAlone ? undefined : table.cols[line + 1]]
    return { x: Math.max(before + NARROWEST, Math.min(after - NARROWEST, at + dx)), y: first[1], width: 0, height: last[2] - first[1] }
  }
  if (kind === 'whole') return { x: left + dx, y: first[1] + dy, width: right - left, height: last[2] - first[1] }
  const row = rowOf(table, line)
  return kind === 'row' && row ? { x: left, y: Math.max(row[1] + LOWEST, row[2] + dy), width: right - left, height: 0 } : null
}

export type Knob = { x: number; y: number; grip: Grip }

export function knobsAt(grid: Grid, x: number, y: number): readonly Knob[] {
  const holding = grid.tables.map((table, index) => ({ table, index })).filter(({ table: { cols, rows } }) => x >= (cols[0] ?? Infinity) && x <= (cols.at(-1) ?? -Infinity) && y >= (rows[0]?.[1] ?? Infinity) && y <= (rows.at(-1)?.[2] ?? -Infinity))
  const inner = holding.toSorted((one, other) => other.table.deep - one.table.deep)[0]
  if (!inner) return []
  const { table: { cols, rows, rtl }, index } = inner
  const line = Math.max(1, cols.findIndex((at, column) => column > 0 && at >= x))
  const row = rows.find(([, , bottom]) => bottom >= y) ?? rows[0]!
  const [left, right, across] = [cols[0]!, cols.at(-1)!, cols[line]!]
  const [top, bottom] = [rows[0]![1], rows.at(-1)![2]]
  const wanted: readonly (readonly [Kind, number, number, number])[] = [
    ['whole', 0, rtl ? right : left, top],
    ['column', line, across, top],
    ['row', row[0], right, row[2]],
    ['addColumn', rtl ? cols.length - 1 - line : line, across, bottom],
    ['addRow', row[0] + 1, left, row[2]],
  ]
  return wanted.flatMap(([kind, line, atX, atY]) => {
    const grip = grid.grips.find((grip) => grip[4] === kind && grip[5] === line && grip[6] === index)
    return grip ? [{ x: atX, y: atY, grip }] : []
  })
}
