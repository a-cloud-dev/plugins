import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, test } from 'vitest'
import { windowOf } from '../realKind'
import { openSheet, sheetWasmBuilt } from './realSheet'
import { StatusView } from './Status'
import type { GridView } from './types'

describe.skipIf(!sheetWasmBuilt)('the status bar of a workbook', () => {
  test('shows the sheet, the selection and count, sum and average of the numbers in it', async () => {
    const session = await openSheet()
    await session.run('selection.set', { range: 'B2:C3' })
    const html = renderToStaticMarkup(<StatusView view={await windowOf<GridView>(session, { rows: 1, cols: 1 })} />)
    expect(html).toContain('>book<')
    expect(html).toContain('B2:C3')
    expect(html).toContain('Count: 4')
    expect(html).toContain('Sum: 14.75')
    expect(html).toContain('Average: 3.6875')
    await session.run('selection.set', { range: 'A1' })
    expect(renderToStaticMarkup(<StatusView view={await windowOf<GridView>(session, { rows: 1, cols: 1 })} />)).not.toContain('Sum')
  })
})
