import { useState, type KeyboardEvent, type MouseEvent } from 'react'
import { useWords } from '../../core/words.ts'

const ROWS = 8
const COLS = 10

function pick(event: MouseEvent, rows: number, cols: number, choose: (rows: number, cols: number) => void): void {
  const [row = rows, col = cols] = ((event.target as HTMLElement).dataset.size ?? '').split(' ').filter(Boolean).map(Number)
  choose(row, col)
}

export function TableGrid({ onChoose }: { onChoose: (rows: number, cols: number) => void }) {
  const say = useWords()
  const [[rows, cols], setSize] = useState<readonly [number, number]>([1, 1])
  const step = (event: KeyboardEvent) => {
    const by = { ArrowDown: [1, 0], ArrowUp: [-1, 0], ArrowRight: [0, 1], ArrowLeft: [0, -1] }[event.key]
    if (event.key === 'Enter') return void (event.preventDefault(), onChoose(rows, cols))
    if (!by) return
    event.preventDefault()
    event.stopPropagation()
    setSize([Math.min(ROWS, Math.max(1, rows + (by[0] ?? 0))), Math.min(COLS, Math.max(1, cols + (by[1] ?? 0)))])
  }
  const label = say([`Table ${cols} × ${rows}`, `Tabelle ${cols} × ${rows}`])
  return (
    <div className="table-grid">
      <h4 aria-live="polite">{label}</h4>
      <button type="button" aria-label={label} onKeyDown={step} onClick={(event) => pick(event, rows, cols, onChoose)} style={{ gridTemplateColumns: `repeat(${COLS}, 18px)` }}>
        {Array.from({ length: ROWS * COLS }, (_, index) => {
          const row = Math.floor(index / COLS) + 1
          const col = (index % COLS) + 1
          return <i key={index} data-size={`${row} ${col}`} className={row <= rows && col <= cols ? 'in' : undefined} onPointerEnter={() => setSize([row, col])} />
        })}
      </button>
    </div>
  )
}
