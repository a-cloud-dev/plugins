import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, test } from 'vitest'
import { GridBody } from './GridBody'
import { windowOf } from '../realKind'
import { openSheet, sheetWasmBuilt } from './realSheet'
import type { GridView } from './types'

describe.skipIf(!sheetWasmBuilt)('the grid drawn from the view of the real engine', () => {
  test('headers, values, bold, selection and freeze lines', async () => {
    const session = await openSheet()
    await session.run('home.bold', { range: 'A1:D1' })
    await session.run('selection.set', { range: 'B2:C3', active: 'B2' })
    await session.run('view.freezePanes', { cell: 'B2' })
    const view = await windowOf<GridView>(session, { rows: 6, cols: 6 })
    const html = renderToStaticMarkup(<GridBody view={view} label="Sheet" />)
    expect(html).toContain('role="grid"')
    for (const letter of ['A', 'B', 'C', 'D', 'E', 'F']) expect(html).toContain(`data-column="${'ABCDEF'.indexOf(letter)}"`)
    expect(html).toContain('data-row="0"')
    expect(html).toContain('Pen')
    expect(html).toContain('20.5')
    expect(html).toContain('font-semibold')
    expect(html).toContain('data-testid="grid-selection"')
    expect(html).toContain('data-testid="grid-freeze-rows"')
    expect(html).toContain('data-testid="grid-freeze-cols"')
  })

  test('hidden rows and columns are left out and scrolling keeps the frozen lines', async () => {
    const session = await openSheet()
    await session.run('selection.set', { range: 'C1:C1' })
    await session.run('home.hideColumns')
    await session.run('view.freezePanes', { cell: 'B2' })
    const view = await windowOf<GridView>(session, { row: 2, col: 1, rows: 3, cols: 3 })
    expect(view.colIndex).not.toContain(2)
    expect(view.rowIndex.slice(0, 2)).toEqual([0, 2])
    const html = renderToStaticMarkup(<GridBody view={view} label="Sheet" />)
    expect(html).not.toContain('data-column="2"')
  })
})
