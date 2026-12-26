import type { Choices } from '../../ui/fields.ts'
import type { Model } from '../model.ts'
import type { Making } from '../../ui/sending.ts'
import { areaName, areaNames, letters, sheetPrefix } from '../names.ts'

export { amount, check, choice, said, same, text, type Choices } from '../../ui/fields.ts'

export { send, sendAll } from '../../ui/sending.ts'

export type Make = Making<Model>

export const selected = ({ state }: Model): string => areaNames(state.view.ranges)

export const firstArea = ({ state }: Model): string => (state.view.ranges[0] ? areaName(state.view.ranges[0]) : state.view.cell.name)

export const sheetNow = ({ state }: Model): string => sheetPrefix(state.view.sheets[state.view.sheet]?.name ?? '')


export type Column = { letter: string; title: string }

export async function region(model: Model): Promise<{ range: string; columns: readonly Column[]; header: boolean }> {
  const { status, view } = model.state
  const [top, left, bottom, right] = view.ranges[0] ?? [0, 0, 0, 0]
  const own = top !== bottom || left !== right
  let area = status.table?.range ?? view.ranges[0] ?? ([0, 0, 0, 0] as const)
  if (!status.table && !own) {
    const found = await model.session.engine.call<readonly [number, number, number, number] | null>('region')
    if (found) area = found
  }
  const [from, first, to, last] = area
  const end = Math.min(last, first + 200)
  const read = await model.session.ask<{ values: unknown[][] }>('sheet.read', { range: areaName([from, first, from, end]) })
  const row = read?.values[0] ?? []
  const names = row.map((value) => (typeof value === 'string' ? value : ''))
  const header = status.table !== null || (to > from && names.length > 0 && names.every((name) => name !== ''))
  const columns = Array.from({ length: end - first + 1 }, (_, at) => {
    const letter = letters(first + at)
    return { letter, title: header && names[at] ? names[at] : letter }
  })
  return { range: areaName(area), columns, header }
}

export const columnChoices = (columns: readonly Column[]): Choices =>
  columns.map(({ letter, title }) => [letter, title === letter ? [`Column ${letter}`, `Spalte ${letter}`] : [`${title} (${letter})`, `${title} (${letter})`]])
