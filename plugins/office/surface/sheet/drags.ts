import type { PointerEvent } from 'react'
import type { Params } from '../core/session.ts'
import { lineNear, placeOf, type Break } from './draw/breaks.ts'
import type { Hit } from './draw/lens.ts'
import { areaName, cellName, LAST_COL, LAST_ROW } from './names.ts'
import type { SheetSession } from './session.ts'
import type { Stage } from './stage.ts'
import type { Area, Table } from './types.ts'
import type { Zone } from './zones.ts'

export type Drag = { move: (hit: Hit, event: PointerEvent) => void; up: (event: PointerEvent) => void }
export type Hands = { stage: Stage; session: SheetSession }

type Edge = Extract<Zone, { kind: 'edge' }>

export function linesOf(zone: Edge, ranges: readonly Area[]): Params {
  const [at] = zone.line
  const whole = ranges.filter(([top, left, bottom, right]) => (zone.rows ? left === 0 && right === LAST_COL && at >= top && at <= bottom : top === 0 && bottom === LAST_ROW && at >= left && at <= right))
  const areas = whole.length ? ranges : [zone.rows ? ([at, 0, at, LAST_COL] as Area) : ([0, at, LAST_ROW, at] as Area)]
  return { [zone.rows ? 'rows' : 'cols']: areas.map(areaName).join(',') }
}

export function resizing({ stage, session }: Hands, zone: Edge): Drag {
  const { rows, line } = zone
  const frame = stage.framed(rows ? [0, line[1], 0, line[2]] : [line[1], 0, line[2], 0])
  let size = line[2]
  const shown = () => {
    const at = rows ? (frame?.top ?? 0) + size * stage.zoom : (frame?.left ?? 0) + size * stage.zoom
    stage.guide = rows ? { x: null, y: at, text: `${Math.round(size)} px` } : { x: at, y: null, text: `${Math.round(size)} px` }
    stage.paint()
  }
  shown()
  return {
    move: (hit) => {
      size = Math.max(0, (rows ? hit.y : hit.x) - line[1])
      shown()
    },
    up: () => {
      stage.guide = null
      stage.paint()
      if (Math.abs(size - line[2]) < 1) return
      const params = linesOf(zone, session.store.get().view.ranges)
      if (size < 2) void session.run(rows ? 'home.hideRows' : 'home.hideColumns', params)
      else void session.run(rows ? 'home.rowHeight' : 'home.columnWidth', { ...params, [rows ? 'height' : 'width']: Math.round(size) })
    },
  }
}

export function breaking({ stage, session }: Hands, held: Break): Drag {
  const { rows, line } = held
  let to = line
  const shown = (at: number) => {
    const frame = stage.framed(rows ? [0, at, 0, 0] : [at, 0, 0, 0])
    stage.guide = frame && (rows ? { x: null, y: frame.top, text: '' } : { x: frame.left, y: null, text: '' })
    stage.paint()
  }
  shown(held.at)
  return {
    move: (hit) => {
      const lens = stage.lens()
      if (!lens) return
      const lines = rows ? lens.window.rows : lens.window.cols
      to = lineNear(lines, rows ? hit.y : hit.x)
      const place = placeOf(lines, to)
      if (place !== null) shown(place)
    },
    up: () => {
      stage.guide = null
      stage.paint()
      if (to !== line) void session.run('surface.break', { rows, from: line, to })
    },
  }
}

export function filling({ stage, session }: Hands): Drag {
  const source = session.store.get().view.ranges[0] ?? ([0, 0, 0, 0] as Area)
  const [top, left, bottom, right] = source
  let target: Area = source
  return {
    move: ({ row, col }) => {
      const down = row > bottom ? row - bottom : row < top ? top - row : 0
      const across = col > right ? col - right : col < left ? left - col : 0
      target = down >= across ? [Math.min(top, down ? row : top), left, Math.max(bottom, down ? row : bottom), right] : [top, Math.min(left, col), bottom, Math.max(right, col)]
      stage.ring([{ area: target, colour: 'rgb(120 120 130)', dashed: true, width: 1.5 }])
    },
    up: (event) => {
      stage.ring([])
      if (areaName(target) === areaName(source)) return
      void session.run('edit.autoFill', { source: areaName(source), target: areaName(target), ...(event.ctrlKey || event.metaKey ? { mode: 'alternate' } : {}) })
    },
  }
}

export function growing({ stage, session }: Hands, { name, range, headerRow, totalRow }: Table): Drag {
  const [top, left] = range
  const least = top + Number(headerRow) + Number(totalRow)
  let to = range
  return {
    move: ({ row, col }) => {
      to = [top, left, Math.max(least, row), Math.max(left, col)]
      stage.ring([{ area: to, colour: 'rgb(120 120 130)', width: 2 }])
    },
    up: () => {
      stage.ring([])
      if (areaName(to) !== areaName(range)) void session.run('table.resize', { table: name, range: areaName(to) })
    },
  }
}

export async function fillDown({ session }: Hands): Promise<void> {
  const [top, left, bottom, right] = session.store.get().view.ranges[0] ?? [0, 0, 0, 0]
  for (const col of [left - 1, right + 1]) {
    if (col < 0) continue
    const values = await session.ask<unknown[][]>('sheet.read', { range: areaName([bottom + 1, col, bottom + 100_000, col]) })
    const empty = values?.findIndex(([value]) => value === null || value === '') ?? 0
    const count = empty < 0 ? (values?.length ?? 0) : empty
    if (count > 0) return void session.run('edit.autoFill', { source: areaName([top, left, bottom, right]), target: areaName([top, left, bottom + count, right]) })
  }
}

export function moving({ stage, session }: Hands, from: Hit, replace: (to: string) => void): Drag {
  const source = session.store.get().view.ranges[0] ?? ([0, 0, 0, 0] as Area)
  const [top, left, bottom, right] = source
  let to = source
  return {
    move: ({ row, col }) => {
      const down = Math.max(0, top + row - Math.min(bottom, Math.max(top, from.row)))
      const across = Math.max(0, left + col - Math.min(right, Math.max(left, from.col)))
      to = [down, across, down + bottom - top, across + right - left]
      stage.ring([{ area: to, colour: 'rgb(120 120 130)', width: 2 }])
    },
    up: (event) => {
      stage.ring([])
      if (to[0] === top && to[1] === left) return
      if (event.ctrlKey || event.metaKey) return void session.run('edit.copy').then(() => session.run('edit.paste', { at: cellName(to[0], to[1]) }))
      replace(cellName(to[0], to[1]))
    },
  }
}
