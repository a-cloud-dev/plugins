type Box = readonly [number, number, number, number]
export type Placed = { text: string; box: Box; bold: boolean; turned: number }
export type Cell = { column: number; text: string; bold: boolean }
export type Grid = { rows: Cell[][]; widths: number[] }

type Line = { text: string; left: number; right: number; middle: number; height: number; bold: boolean }
type Row = { lines: Line[]; middle: number; height: number }
type Span = { left: number; right: number }

const SAME_ROW = 0.55
const SAME_TABLE = 3.2
const POINTS_PER_LETTER = 5.4
const LONE = 12
const NARROWEST = 8
const WIDEST = 60

function upright([left, top, width, height]: Box, turned: number): Box {
  if (turned === 90) return [top, -left - width, height, width]
  if (turned === 180) return [-left - width, -top - height, width, height]
  if (turned === 270) return [-top - height, left, height, width]
  return [left, top, width, turned === 0 ? height : Math.min(height, LONE)]
}

function alike(blocks: readonly Placed[]): Placed[][] {
  const groups = new Map<number, Placed[]>()
  for (const block of blocks) {
    const turned = ((Math.round(block.turned) % 360) + 360) % 360
    groups.set(turned, [...(groups.get(turned) ?? []), block])
  }
  return [...groups].map(([turned, group]) => group.map((block) => ({ ...block, box: upright(block.box, turned) }))).toSorted((a, b) => b.length - a.length)
}

function linesOf({ text, box: [left, top, width, height], bold }: Placed): Line[] {
  const parts = text.split('\n')
  const each = height / parts.length
  return parts.map((part, at) => ({ text: part.trim(), left, right: left + width, middle: top + each * (at + 0.5), height: each, bold })).filter((line) => line.text !== '')
}

function rowsOf(lines: Line[]): Row[] {
  const rows: Row[] = []
  for (const line of lines.toSorted((a, b) => a.middle - b.middle)) {
    const row = rows.at(-1)
    const together = row && line.middle - row.middle < SAME_ROW * Math.min(row.height, line.height) && !row.lines.some((other) => line.left < other.right && other.left < line.right)
    if (row && together) row.lines.push(line)
    else rows.push({ lines: [line], middle: line.middle, height: line.height })
  }
  for (const row of rows) row.lines.sort((a, b) => a.left - b.left)
  return rows
}

function columnsOf(table: Row[]): Span[] {
  const spans: Span[] = []
  for (const { left, right } of table.flatMap(({ lines }) => lines).toSorted((a, b) => a.left - b.left)) {
    const last = spans.at(-1)
    if (last && left < last.right) last.right = Math.max(last.right, right)
    else spans.push({ left, right })
  }
  return spans
}

function belongs(row: Row, table: Row[]): boolean {
  const before = table.at(-1)
  if (!before || row.middle - before.middle > SAME_TABLE * Math.max(row.height, before.height)) return false
  if (row.lines.length > 1) return table.some(({ lines }) => lines.length > 1)
  if (before.lines.length === 1) return false
  const columns = columnsOf(table)
  const [line] = row.lines
  return columns.length > 1 && line !== undefined && columns.filter(({ left, right }) => line.left < right && left < line.right).length === 1
}

function tablesOf(rows: Row[]): Row[][] {
  const tables: Row[][] = []
  for (const row of rows) {
    const table = tables.at(-1)
    if (table && belongs(row, table)) table.push(row)
    else tables.push([row])
  }
  return tables
}

export function gridOf(blocks: readonly Placed[]): Grid {
  const rows: Cell[][] = []
  const widths: number[] = []
  for (const table of alike(blocks).flatMap((group) => tablesOf(rowsOf(group.flatMap(linesOf))))) {
    const columns = columnsOf(table)
    if (table.length > 1) for (const [at, { left, right }] of columns.entries()) widths[at] = Math.min(WIDEST, Math.max(widths[at] ?? NARROWEST, Math.ceil((right - left) / POINTS_PER_LETTER) + 2))
    for (const { lines } of table) {
      const cells: Cell[] = []
      for (const { text, left, bold } of lines) {
        const column = columns.findIndex((span) => left < span.right)
        const last = cells.at(-1)
        if (last?.column === column) last.text += ` ${text}`
        else cells.push({ column, text, bold })
      }
      rows.push(cells)
    }
  }
  return { rows, widths: Array.from(widths, (width) => width ?? NARROWEST) }
}
