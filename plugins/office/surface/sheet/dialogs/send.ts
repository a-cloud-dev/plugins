import type { Params } from '../../core/session.ts'
import type { Words } from '../../core/words.ts'
import type { Field, FormSpec } from '../../ui/FormDialog.tsx'
import type { Model } from '../model.ts'
import { areaName, areaNames, letters, sheetPrefix } from '../names.ts'

export type Make = (model: Model, params?: Params) => FormSpec | null | Promise<FormSpec | null>
export type Choices = readonly (readonly [string, Words])[]

export const send = (model: Model, id: string, params: Params): Promise<string | null> => model.session.tried(id, params)

export async function sendAll(model: Model, wanted: readonly (readonly [string, Params])[]): Promise<string | null> {
  for (const [id, params] of wanted) {
    const refused = await send(model, id, params)
    if (refused) return refused
  }
  return null
}

export const selected = ({ state }: Model): string => areaNames(state.view.ranges)

export const firstArea = ({ state }: Model): string => (state.view.ranges[0] ? areaName(state.view.ranges[0]) : state.view.cell.name)

export const sheetNow = ({ state }: Model): string => sheetPrefix(state.view.sheets[state.view.sheet]?.name ?? '')

export const text = (key: string, words: Words, more: Partial<Extract<Field, { type: 'text' }>> = {}): Field => ({ key, words, type: 'text', ...more })
export const check = (key: string, words: Words, more: { section?: Words } = {}): Field => ({ key, words, type: 'check', ...more })
export const choice = (key: string, words: Words, options: Choices, more: { section?: Words } = {}): Field => ({ key, words, type: 'choice', options, ...more })
export const amount = (key: string, words: Words, more: Partial<Extract<Field, { type: 'number' }>> = {}): Field => ({ key, words, type: 'number', unit: 'plain', ...more })

export const same = (names: readonly string[]): Choices => names.map((name) => [name, [name, name]])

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

export const said = (words: Words, note: Words): FormSpec => ({ words, note, start: {}, fields: [], done: () => Promise.resolve(null) })
