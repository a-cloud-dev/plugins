import type { CSSProperties } from 'react'
import { cn } from '@/ui/cn'
import { cellsByPosition, columnName, offsets, rectOf, total } from './model'
import type { GridCell, GridView, Rect } from './types'

export const HEADER_WIDTH = 48
export const HEADER_HEIGHT = 24
const CELL_FONT = 13

const ALIGN: Readonly<Record<GridCell['a'], string>> = { left: 'justify-start text-left', center: 'justify-center text-center', right: 'justify-end text-right' }

function place(rect: Rect): CSSProperties {
  return { left: rect.left, top: rect.top, width: rect.width, height: rect.height }
}

function Cell({ cell, rect, zoom }: { cell: GridCell; rect: Rect; zoom: number }) {
  const style: CSSProperties = { ...place(rect), color: cell.fg, backgroundColor: cell.bg, fontSize: CELL_FONT * zoom }
  return (
    <div
      role="gridcell"
      data-cell={`${cell.r}:${cell.c}`}
      style={style}
      className={cn('absolute flex items-center overflow-hidden px-1', ALIGN[cell.a], cell.b && 'font-semibold', cell.i && 'italic', cell.u && 'underline', cell.w ? 'whitespace-normal' : 'whitespace-nowrap')}
    >
      {cell.t}
    </div>
  )
}

function Lines({ view, columns, rows }: { view: GridView; columns: number[]; rows: number[] }) {
  if (!view.gridlines) return null
  const width = total(view.colWidths)
  const height = total(view.rowHeights)
  return (
    <>
      {rows.map((top, position) => <div key={`h${view.rowIndex[position]}`} className="absolute h-px bg-border" style={{ left: 0, width, top: top + (view.rowHeights[position] ?? 0) - 1 }} />)}
      {columns.map((left, position) => <div key={`v${view.colIndex[position]}`} className="absolute w-px bg-border" style={{ top: 0, height, left: left + (view.colWidths[position] ?? 0) - 1 }} />)}
    </>
  )
}

function ColumnHeaders({ view, columns, selected }: { view: GridView; columns: number[]; selected: Set<number> }) {
  return (
    <div className="absolute top-0 right-0 z-10 overflow-hidden border-b border-border bg-sidebar" style={{ left: HEADER_WIDTH, height: HEADER_HEIGHT }}>
      {view.colIndex.map((col, position) => (
        <div
          key={col}
          data-column={col}
          className={cn('absolute flex items-center justify-center border-r border-border text-xs text-muted-foreground', selected.has(col) && 'bg-selected font-semibold text-selected-foreground')}
          style={{ left: columns[position], width: view.colWidths[position], height: HEADER_HEIGHT }}
        >
          {columnName(col)}
        </div>
      ))}
    </div>
  )
}

function RowHeaders({ view, rows, selected }: { view: GridView; rows: number[]; selected: Set<number> }) {
  return (
    <div className="absolute bottom-0 left-0 z-10 overflow-hidden border-r border-border bg-sidebar" style={{ top: HEADER_HEIGHT, width: HEADER_WIDTH }}>
      {view.rowIndex.map((row, position) => (
        <div
          key={row}
          data-row={row}
          className={cn('absolute flex items-center justify-center border-b border-border text-xs text-muted-foreground', selected.has(row) && 'bg-selected font-semibold text-selected-foreground')}
          style={{ top: rows[position], height: view.rowHeights[position], width: HEADER_WIDTH }}
        >
          {row + 1}
        </div>
      ))}
    </div>
  )
}

function span(from: number, count: number): Set<number> {
  return new Set(Array.from({ length: count }, (_, i) => from + i))
}

export function GridBody({ view, label, zoom = 1 }: { view: GridView; label: string; zoom?: number }) {
  const columns = offsets(view.colWidths)
  const rows = offsets(view.rowHeights)
  const axes = { columns: { index: view.colIndex, sizes: view.colWidths }, rows: { index: view.rowIndex, sizes: view.rowHeights } }
  const cells = cellsByPosition(view.cells)
  const selectedColumns = new Set(view.selection.flatMap((box) => [...span(box.x, box.w)]))
  const selectedRows = new Set(view.selection.flatMap((box) => [...span(box.y, box.h)]))
  const positions = new Map(view.rowIndex.map((row, position) => [row, position]))
  const places = new Map(view.colIndex.map((col, position) => [col, position]))
  return (
    <div role="grid" aria-label={label} aria-rowcount={view.used?.rows} aria-colcount={view.used?.cols} data-testid="grid" className="absolute inset-0 overflow-hidden bg-background">
      <div className="absolute z-10 border-r border-b border-border bg-sidebar" style={{ left: 0, top: 0, width: HEADER_WIDTH, height: HEADER_HEIGHT }} />
      <ColumnHeaders view={view} columns={columns} selected={selectedColumns} />
      <RowHeaders view={view} rows={rows} selected={selectedRows} />
      <div className="absolute overflow-hidden" style={{ left: HEADER_WIDTH, top: HEADER_HEIGHT, right: 0, bottom: 0 }}>
        <Lines view={view} columns={columns} rows={rows} />
        {[...cells.values()].map((cell) => {
          const row = positions.get(cell.r)
          const col = places.get(cell.c)
          if (row === undefined || col === undefined) return null
          const rect = { left: columns[col] ?? 0, top: rows[row] ?? 0, width: view.colWidths[col] ?? 0, height: view.rowHeights[row] ?? 0 }
          return <Cell key={`${cell.r}:${cell.c}`} cell={cell} rect={rect} zoom={zoom} />
        })}
        {view.freeze ? <FreezeLines view={view} columns={columns} rows={rows} /> : null}
        {view.selection.map((box, index) => {
          const rect = rectOf(axes.columns, axes.rows, box)
          return rect ? <div key={index} data-testid="grid-selection" className="pointer-events-none absolute border-2 border-primary bg-primary/10" style={place(rect)} /> : null
        })}
      </div>
    </div>
  )
}

function FreezeLines({ view, columns, rows }: { view: GridView; columns: number[]; rows: number[] }) {
  const frozenRows = view.rowIndex.filter((row) => row < (view.freeze?.rows ?? 0)).length
  const frozenCols = view.colIndex.filter((col) => col < (view.freeze?.cols ?? 0)).length
  return (
    <>
      {frozenRows > 0 ? <div data-testid="grid-freeze-rows" className="pointer-events-none absolute h-0.5 bg-muted-foreground/60" style={{ left: 0, width: total(view.colWidths), top: (rows[frozenRows - 1] ?? 0) + (view.rowHeights[frozenRows - 1] ?? 0) - 1 }} /> : null}
      {frozenCols > 0 ? <div data-testid="grid-freeze-cols" className="pointer-events-none absolute w-0.5 bg-muted-foreground/60" style={{ top: 0, height: total(view.rowHeights), left: (columns[frozenCols - 1] ?? 0) + (view.colWidths[frozenCols - 1] ?? 0) - 1 }} /> : null}
    </>
  )
}
