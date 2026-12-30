export type Cell = { words: string; across: number; down: number; isHead: boolean }

const WIDE = 80
const MOST_WIDE = 45
const LONG = 30
const NUMBER = /^[-+−–$]*[\d.,'’\s]*\d[\d.,'’\s]*(?:\\?%|€|\\\$|£)?$/

function laid(rows: readonly Cell[][]): Cell[][] {
  const below = new Map<string, number>()
  return rows.map((row, down) => {
    const cells: Cell[] = []
    let at = 0
    const skip = () => {
      for (let across = below.get(`${down}:${at}`); across; across = below.get(`${down}:${at}`)) {
        cells.push({ words: '', across, down: 1, isHead: false })
        at += across
      }
    }
    for (const cell of row) {
      skip()
      for (let next = 1; next < Math.min(cell.down, rows.length - down); next += 1) below.set(`${down + next}:${at}`, cell.across)
      cells.push(cell)
      at += cell.across
    }
    skip()
    return cells
  })
}

const widthOf = (row: readonly Cell[]): number => row.reduce((sum, { across }) => sum + across, 0)

function columnsOf(rows: readonly Cell[][], width: number): string {
  const columns: string[][] = Array.from({ length: width }, () => [])
  for (const row of rows) {
    let at = 0
    for (const { words, across, isHead } of row) {
      if (across === 1 && words !== '' && !isHead) columns[at]?.push(words)
      at += across
    }
  }
  const lengths = columns.map((words) => Math.min(MOST_WIDE, Math.max(3, ...words.map((one) => one.length))))
  const isLong = columns.some((words) => words.some((one) => one.length > MOST_WIDE))
  const all = lengths.reduce((sum, one) => sum + one, 0)
  if (isLong || all > WIDE) return lengths.map((one) => `p{${Math.max(0.05, (one / all) * (1 - 0.03 * width)).toFixed(2)}\\linewidth}`).join('')
  return columns.map((words) => (words.length > 0 && words.every((one) => NUMBER.test(one)) ? 'r' : 'l')).join('')
}

export function tableWords(given: readonly Cell[][], caption: string): { words: string; needs: string[] } {
  const rows = laid(given.filter((row) => row.length > 0))
  const width = Math.max(0, ...rows.map(widthOf))
  if (width === 0) return { words: '', needs: [] }
  const lines = rows.map((row) => {
    const cells = row.map(({ words, across }) => (across > 1 ? `\\multicolumn{${across}}{l}{${words}}` : words))
    const line = [...cells, ...Array.from({ length: width - widthOf(row) }, () => '')].join(' & ')
    return `    ${/^\s*[[*]/.test(line) ? '{}' : ''}${line} \\\\`
  })
  const heads = Math.max(1, rows.findIndex((row) => row.some(({ isHead }) => !isHead)))
  const head = lines.slice(0, heads)
  const rest = lines.slice(heads)
  const columns = columnsOf(rows, width)
  const named = caption ? `\\caption{${caption}}` : ''
  if (rows.length > LONG) {
    const top = named ? [`    ${named} \\\\`] : []
    return { words: [`\\begin{longtable}{${columns}}`, ...top, '    \\hline', ...head, '    \\hline', '    \\endhead', ...rest, '    \\hline', '\\end{longtable}'].join('\n'), needs: ['longtable'] }
  }
  const inner = [`  \\begin{tabular}{${columns}}`, '    \\hline', ...head, '    \\hline', ...rest, ...(rest.length > 0 ? ['    \\hline'] : []), '  \\end{tabular}']
  return { words: ['\\begin{table}[ht]', '  \\centering', ...(named ? [`  ${named}`, '  \\medskip'] : []), ...inner, '\\end{table}'].join('\n'), needs: [] }
}
