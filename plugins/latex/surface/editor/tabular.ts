import { isFormula } from './checking.ts'

export type Pasted = { words: string; across: number }[][]

const MOST_CELLS = 5000
const NUMBER = /^[-+−–]?[\d.,'’\s]*\d[\d.,'’\s]*(?:%|€|\$|£)?$/
const SIGNS: Record<string, string> = { '\\': '\\textbackslash{}', '~': '\\textasciitilde{}', '^': '\\textasciicircum{}', '<': '$<$', '>': '$>$' }

export const escaped = (words: string): string => words.replace(/\s+/g, ' ').replace(/[\\~^<>&%$#_{}]/g, (sign) => SIGNS[sign] ?? `\\${sign}`)

const widthOf = (rows: Pasted): number => Math.max(...rows.map((row) => row.reduce((sum, { across }) => sum + across, 0)))

export function rowsWords(rows: Pasted): string {
  const width = widthOf(rows)
  return rows
    .map((row) => {
      const cells = row.map(({ words, across }) => (across > 1 ? `\\multicolumn{${across}}{c}{${escaped(words.trim())}}` : escaped(words.trim())))
      const missing = width - row.reduce((sum, { across }) => sum + across, 0)
      const line = [...cells, ...Array.from({ length: missing }, () => '')].join(' & ')
      return `${/^[[*]/.test(line) ? '{}' : ''}${line} \\\\`
    })
    .join('\n')
}

function sides(rows: Pasted): string {
  const columns: string[][] = Array.from({ length: widthOf(rows) }, () => [])
  for (const row of rows.slice(1)) {
    let at = 0
    for (const { words, across } of row) {
      if (across === 1 && words.trim() !== '') columns[at]?.push(words.trim())
      at += across
    }
  }
  return columns.map((words) => (words.length > 0 && words.every((one) => NUMBER.test(one)) ? 'r' : 'l')).join('')
}

export function tabularWords(rows: Pasted): string {
  const [head = '', ...rest] = rowsWords(rows).split('\n').map((line) => `  ${line}`)
  return ['\\begin{table}[ht]', '  \\centering', `  \\begin{tabular}{${sides(rows)}}`, '  \\hline', head, '  \\hline', ...rest, ...(rest.length > 0 ? ['  \\hline'] : []), '  \\end{tabular}', '\\end{table}'].join('\n')
}

export function isTextAt(before: string): boolean {
  const line = before.slice(before.lastIndexOf('\n') + 1)
  if (/(?:^|[^\\])(?:\\\\)*%/.test(line)) return false
  for (const name of ['verbatim', 'lstlisting', 'minted', 'comment']) if (before.lastIndexOf(`\\begin{${name}`) > before.lastIndexOf(`\\end{${name}`)) return false
  return !isFormula(before)
}

export const isInTabular = (before: string): boolean => {
  const open = Math.max(...['tabular', 'longtable', 'array'].map((name) => before.lastIndexOf(`\\begin{${name}`)))
  return open >= 0 && open > Math.max(...['tabular', 'longtable', 'array'].map((name) => before.lastIndexOf(`\\end{${name}`)))
}

export function tableIn(html: string): Pasted | null {
  if (!/<table/i.test(html)) return null
  const { body } = new DOMParser().parseFromString(html, 'text/html')
  const [table, ...others] = body.querySelectorAll('table')
  if (!table || others.length > 0) return null
  const around = (body.textContent ?? '').replace(table.textContent ?? '', '')
  if (around.trim() !== '') return null
  const filled = new Set<string>()
  const rows = [...table.rows].map((row, down) => {
    const cells: Pasted[number] = []
    let at = 0
    const skip = () => {
      for (; filled.has(`${down}:${at}`); at += 1) cells.push({ words: '', across: 1 })
    }
    for (const { textContent, colSpan, rowSpan } of row.cells) {
      skip()
      const across = Math.min(colSpan, 100)
      for (let below = 1; below < Math.min(rowSpan, table.rows.length - down); below += 1) for (let beside = 0; beside < across; beside += 1) filled.add(`${down + below}:${at + beside}`)
      cells.push({ words: textContent ?? '', across })
      at += across
    }
    skip()
    return cells
  })
  const some = rows.filter((row) => row.some(({ words }) => words.trim() !== ''))
  const width = some.length > 0 ? widthOf(some) : 0
  return width * some.length > 1 && width * some.length <= MOST_CELLS ? some : null
}
