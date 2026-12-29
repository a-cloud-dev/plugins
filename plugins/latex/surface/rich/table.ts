import { closing } from './reading.ts'

export type Cell = { from: number; to: number; source: string; across: number; gaps: [string, string] }
export type Grid = { rows: Cell[][]; ends: number[]; columns: string[]; spec: [number, number]; body: [number, number] }
export type Change = { from: number; to: number; insert: string }

const RULES = /^(?:\s|%[^\n]*\n|\\(?:hline|toprule|midrule|bottomrule|endhead|endfirsthead|addlinespace)(?:\[[^\]]*\])?|\\(?:cline|cmidrule)(?:\([^)]*\))?\{[^}]*\})+/
const COLUMN = /(?:[>@!]\{(?:[^{}]|\{[^{}]*\})*\}|\|)*(?:[pmbXwW](?:\{(?:[^{}]|\{[^{}]*\})*\}){0,2}|[lcrSLCRJ])(?:[<@!]\{(?:[^{}]|\{[^{}]*\})*\}|\|)*/g
const ACROSS = /^\\multicolumn\{(\d+)\}\{[^}]*\}\{([\s\S]*)\}$/

function columnsOf(spec: string): string[] {
  const plain = spec.replace(/\*\{(\d+)\}\{((?:[^{}]|\{[^{}]*\})*)\}/g, (_, count: string, one: string) => one.repeat(Math.min(Number(count), 40)))
  return plain.match(COLUMN) ?? []
}

function cellAt(source: string, from: number, to: number): Cell {
  const words = source.slice(from, to)
  const rules = RULES.exec(words)?.[0].length ?? 0
  const rest = words.slice(rules)
  const inner = rest.trim()
  const isBlank = words.trim() === '' && !words.includes('\n')
  const lead = isBlank ? Math.min(1, words.length) : rules + rest.length - rest.trimStart().length
  const across = Number(ACROSS.exec(inner)?.[1] ?? 1)
  const [start, end] = [from + lead, from + lead + inner.length]
  const isEmpty = inner === ''
  const gaps: [string, string] = [isEmpty && /\S/.test(source[start - 1] ?? '') ? ' ' : '', isEmpty && /\S/.test(source[end] ?? '') ? ' ' : '']
  return { from: start, to: end, source: inner, across, gaps }
}

export function gridOf(source: string): Grid | null {
  const name = /^\\begin\{([^}]+)\}/.exec(source)
  if (!name) return null
  let at = name[0].length
  const skipped = /^(?:\[[^\]]*\])?/.exec(source.slice(at))?.[0].length ?? 0
  at += skipped
  const args = /^tabular[xy]/.test(name[1] ?? '') ? 2 : 1
  let spec: [number, number] = [at, at]
  for (let turn = 0; turn < args; turn += 1) {
    const end = source[at] === '{' ? closing(source, at + 1) : -1
    if (end < 0) return null
    spec = [at + 1, end]
    at = end + 1
    if (turn === 0 && source[at] === '[') at = source.indexOf(']', at) + 1
  }
  const stop = source.lastIndexOf('\\end{')
  if (stop < at) return null
  const body: [number, number] = [at, stop]
  const rows: Cell[][] = []
  const ends: number[] = []
  let row: Cell[] = []
  let start = at
  for (; at < stop; at += 1) {
    const sign = source[at]
    if (sign === '{') {
      const end = closing(source, at + 1)
      if (end < 0) return null
      at = end
    } else if (sign === '%') {
      const end = source.indexOf('\n', at)
      at = end < 0 ? stop : end
    } else if (sign === '&') {
      row.push(cellAt(source, start, at))
      start = at + 1
    } else if (source.startsWith('\\\\', at)) {
      row.push(cellAt(source, start, at))
      const gap = /^\\\\\*?(?:\[[^\]]*\])?/.exec(source.slice(at))?.[0].length ?? 2
      rows.push(row)
      ends.push(at + gap)
      row = []
      start = at + gap
      at = start - 1
    } else if (sign === '\\') {
      if (source.startsWith('\\begin{', at)) return null
      at += 1
    }
  }
  const last = cellAt(source, start, stop)
  if (row.length > 0 || last.source !== '') {
    rows.push([...row, last])
    ends.push(-1)
  }
  return { rows, ends, columns: columnsOf(source.slice(...spec)), spec, body }
}

export const acrossOf = (source: string): string => ACROSS.exec(source)?.[2] ?? source

export function cellChange({ from, to, gaps }: Cell, words: string): Change {
  return { from, to, insert: words === '' ? '' : `${gaps[0]}${words}${gaps[1]}` }
}

export function movedTo(before: readonly string[], after: readonly string[], at: number): number {
  const shifted = at + after.length - before.length
  const isSame = before.slice(0, at + 1).every((one, place) => one === after[place])
  return Math.max(0, Math.min(after.length - 1, !isSame && before[at] === after[shifted] ? shifted : at))
}

export function rowBelow({ rows, ends, columns }: Grid, row: number): Change[] {
  const cells = Math.max(1, columns.length || (rows[0]?.length ?? 1))
  const fresh = `${' & '.repeat(cells - 1).trimEnd() || '~'} \\\\`
  const end = ends[row]
  if (end === undefined) return []
  const last = rows[row]?.at(-1)?.to ?? 0
  return end < 0 ? [{ from: last, to: last, insert: ` \\\\\n${fresh}` }] : [{ from: end, to: end, insert: `\n${fresh}` }]
}

export function withoutRow({ rows, ends, body }: Grid, row: number): Change[] {
  const first = rows[row]?.[0]
  const end = ends[row]
  if (!first || end === undefined || rows.length < 2) return []
  return [{ from: first.from, to: end < 0 ? body[1] : end, insert: '' }]
}

export function columnBeside(grid: Grid, column: number): Change[] {
  const { rows, columns, spec } = grid
  const kept = columns.map((one, at) => (at === column ? `${one}l` : one)).join('')
  const cells = rows.flatMap((row) => {
    const at = placeIn(row, column)
    const cell = row[at]
    return cell ? [{ from: cell.to, to: cell.to, insert: ' & ' }] : []
  })
  return [{ from: spec[0], to: spec[1], insert: kept }, ...cells]
}

export function withoutColumn(source: string, grid: Grid, column: number): Change[] {
  const { rows, columns, spec } = grid
  if (columns.length < 2 || rows.some((row) => row.some(({ across }) => across > 1))) return []
  const kept = columns.filter((_, at) => at !== column).join('')
  const cells = rows.flatMap((row) => {
    const cell = row[column]
    if (!cell) return []
    const next = row[column + 1]
    if (next) return [{ from: cell.from, to: next.from, insert: '' }]
    const and = source.lastIndexOf('&', cell.from)
    return [{ from: and, to: cell.to, insert: '' }]
  })
  return [{ from: spec[0], to: spec[1], insert: kept }, ...cells]
}

export function placeIn(row: readonly Cell[], column: number): number {
  let at = 0
  for (const [place, { across }] of row.entries()) {
    at += across
    if (at > column) return place
  }
  return row.length - 1
}
