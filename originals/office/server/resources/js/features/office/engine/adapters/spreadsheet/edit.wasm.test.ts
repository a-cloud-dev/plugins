import { describe, expect, test } from 'vitest'
import { windowOf } from '../realKind'
import { accept, editOf, goTo, withFunction } from './edit'
import { openSheet, sheetWasmBuilt } from './realSheet'

type Cells = { cells: { r: number; c: number; t: string }[]; active: string; formula: string }

describe.skipIf(!sheetWasmBuilt)('the formula row on the real engine', () => {
  test('the name box jumps to a cell and to a range', async () => {
    const session = await openSheet()
    await goTo(session, 'C3')
    expect((await windowOf<Cells>(session, {})).active).toBe('C3')
    await goTo(session, 'B2:C3')
    expect((await windowOf<{ ranges: string[] }>(session, {})).ranges).toEqual(['B2:C3'])
  })

  test('accept writes the edited text into the active cell and cancel leaves it as it was', async () => {
    const session = await openSheet()
    const store = editOf(session)
    await goTo(session, 'A6')
    store.begin('=B2*10', 'bar')
    expect(store.get().active).toBe(true)
    accept(session, null)
    await session.settled()
    const view = await windowOf<Cells>(session, {})
    expect(view.cells.find((cell) => cell.r === 5 && cell.c === 0)?.t).toBe('40')
    expect(view.formula).toBe('=B2*10')
    expect(store.get().active).toBe(false)
    store.begin('overwritten', 'bar')
    store.cancel()
    accept(session, null)
    await session.settled()
    expect((await windowOf<Cells>(session, {})).formula).toBe('=B2*10')
  })

  test('accept with a move continues on the next row, like Enter', async () => {
    const session = await openSheet()
    await goTo(session, 'A6')
    editOf(session).begin('x', 'grid')
    accept(session, { dr: 1, dc: 0 })
    await session.settled()
    expect((await windowOf<Cells>(session, {})).active).toBe('A7')
  })

  test('the function picker starts a formula or continues the one being typed', () => {
    expect(withFunction({ active: false, text: '', from: 'bar' }, 'SUM')).toBe('=SUM(')
    expect(withFunction({ active: true, text: 'plain', from: 'bar' }, 'SUM')).toBe('=SUM(')
    expect(withFunction({ active: true, text: '=1+', from: 'bar' }, 'AVERAGE')).toBe('=1+AVERAGE(')
  })
})
