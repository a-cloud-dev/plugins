import type { Scene } from './draw/painter.ts'
import { areaOf } from './names.ts'
import type { SheetSession } from './session.ts'
import type { Area, Frame } from './types.ts'
import { frameOf } from './draw/lens.ts'

type Place = { sheet: string; range?: string; cell?: string }
type Arrow = { from: { sheet: string; range: string }; to: { sheet: string; cell: string }; kind: string }

export async function traced(session: SheetSession, kind: string): Promise<Scene['arrows']> {
  const { view, window } = session.store.get()
  if (!window) return []
  const own = view.sheets[view.sheet]?.name
  const at = ({ sheet, range, cell }: Place): Frame | null => {
    const area = sheet === own ? areaOf(range ?? cell ?? '') : null
    return area && frameOf(window, area as Area)
  }
  const cell = view.cell.frame
  if (kind === 'error') {
    const found = await session.ask<{ arrows: Arrow[] }>('formulas.traceError')
    return (found?.arrows ?? []).flatMap(({ from, to, kind: sort }) => {
      const [start, end] = [at(from), at(to)]
      return start && end ? [{ from: start, to: end, error: sort === 'error' }] : []
    })
  }
  const list = await session.ask<Place[]>(kind === 'dependents' ? 'formulas.traceDependents' : 'formulas.tracePrecedents')
  return (list ?? []).flatMap((place) => {
    const frame = at(place)
    if (!frame) return []
    return [kind === 'dependents' ? { from: cell, to: frame, error: false } : { from: frame, to: cell, error: false }]
  })
}

export async function nextError(session: SheetSession): Promise<boolean> {
  const { view } = session.store.get()
  const own = view.sheets[view.sheet]?.name
  const found = await session.ask<{ errors: { sheet: string; cell: string }[] }>('formulas.errorChecking')
  const here = (found?.errors ?? []).filter((error) => error.sheet === own)
  const [row, col] = view.active
  const after = here.find((error) => {
    const [r, c] = areaOf(error.cell) ?? [0, 0]
    return r > row || (r === row && c > col)
  })
  const next = after ?? here[0]
  if (next) await session.run('edit.goTo', { reference: next.cell })
  return next !== undefined
}
