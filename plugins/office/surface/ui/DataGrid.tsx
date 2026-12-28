import { Plus } from 'lucide-react'
import { useRef, type ClipboardEvent, type KeyboardEvent } from 'react'
import { useWords, type Words } from '../core/words.ts'

export type Data = { categories: readonly string[]; series: readonly { name: string; values: readonly (number | null)[] }[] }

const german = (): boolean => document.documentElement.lang.startsWith('de')
const shown = (value: number | null): string => (value === null ? '' : german() ? String(value).replace('.', ',') : String(value))

export function numberOf(text: string): number | null {
  const bare = text.trim().replace(/\s/g, '')
  if (!bare) return null
  const plain = /,\d+$/.test(bare) ? bare.replaceAll('.', '').replace(',', '.') : bare.replace(/,(?=\d{3}(\D|$))/g, '')
  const value = Number(plain)
  return Number.isFinite(value) ? value : null
}

export const rowsOf = ({ categories, series }: Data): string[][] => [['', ...series.map(({ name }) => name)], ...categories.map((name, at) => [name, ...series.map(({ values }) => shown(values[at] ?? null))])]

export function dataOf(rows: readonly (readonly string[])[]): Data {
  const [head = [], ...rest] = rows
  return { categories: rest.map(([name = '']) => name), series: head.slice(1).map((name, at) => ({ name, values: rest.map((row) => numberOf(row[at + 1] ?? '')) })) }
}

type Props = { rows: readonly (readonly string[])[]; onChange: (rows: readonly (readonly string[])[]) => void; list?: boolean; column?: Words }

export function DataGrid({ rows, onChange, list = false, column = ['Series', 'Datenreihe'] }: Props) {
  const say = useWords()
  const table = useRef<HTMLTableElement>(null)
  const wide = rows[0]?.length ?? 0
  const put = (row: number, col: number, block: readonly (readonly string[])[]) => {
    const high = Math.max(rows.length, row + block.length)
    const across = Math.max(wide, col + Math.max(...block.map((line) => line.length)))
    onChange(Array.from({ length: high }, (_, r) => Array.from({ length: across }, (_, c) => block[r - row]?.[c - col] ?? rows[r]?.[c] ?? '')))
  }
  const paste = (event: ClipboardEvent, row: number, col: number) => {
    const text = event.clipboardData.getData('text/plain')
    if (!/[\t\n]/.test(text.trim())) return
    event.preventDefault()
    put(row, col, text.replace(/\r?\n$/, '').split(/\r?\n/).map((line) => line.split('\t')))
  }
  const go = (event: KeyboardEvent, row: number, col: number) => {
    const by = { ArrowUp: -1, ArrowDown: 1, Enter: 1 }[event.key]
    if (!by) return
    event.preventDefault()
    table.current?.querySelector<HTMLInputElement>(`[data-cell="${row + by}:${col}"]`)?.select()
  }
  const remove = (row: number | null, col: number | null) => onChange(rows.filter((_, at) => at !== row).map((line) => line.filter((_, at) => at !== col)))
  return (
    <div className="data">
      <table ref={table}>
        <tbody>
          {rows.map((line, row) => (
            <tr key={row}>
              {line.map((value, col) => (
                <td key={col} className={row && (col || list) ? undefined : 'head'}>
                  {row || col || list ? <input data-cell={`${row}:${col}`} value={value} aria-label={say([`Row ${row + 1}, column ${col + 1}`, `Zeile ${row + 1}, Spalte ${col + 1}`])} onPaste={(event) => paste(event, row, col)} onKeyDown={(event) => go(event, row, col)} onChange={(event) => put(row, col, [[event.currentTarget.value]])} /> : null}
                </td>
              ))}
              <td>
                {row && rows.length > 2 ? (
                  <button type="button" className="ac-icon-button" aria-label={say(['Remove row', 'Zeile entfernen'])} onClick={() => remove(row, null)}>
                    ×
                  </button>
                ) : null}
              </td>
            </tr>
          ))}
          {wide > 2 ? (
            <tr>
              {rows[0]?.map((_, col) => (
                <td key={col}>
                  {col || list ? (
                    <button type="button" className="ac-icon-button" aria-label={say(['Remove column', 'Spalte entfernen'])} onClick={() => remove(null, col)}>
                      ×
                    </button>
                  ) : null}
                </td>
              ))}
            </tr>
          ) : null}
        </tbody>
      </table>
      <p>
        <button type="button" className="ac-button" onClick={() => put(rows.length, 0, [['']])}>
          <Plus size={14} aria-hidden /> {say(['Row', 'Zeile'])}
        </button>
        <button type="button" className="ac-button" onClick={() => put(0, wide, [['']])}>
          <Plus size={14} aria-hidden /> {say(column)}
        </button>
      </p>
    </div>
  )
}
