import type { Params } from '../../core/session.ts'
import type { FormSpec } from '../../ui/FormDialog.tsx'
import type { Model } from '../model.ts'

export { amount, check, choice, said, same, text, type Choices } from '../../ui/fields.ts'

export type Make = (model: Model, params: Params) => FormSpec | null | Promise<FormSpec | null>

export const send = (model: Model, id: string, params: Params): Promise<string | null> => model.session.tried(id, params)

export const sendAll = async (model: Model, steps: readonly (readonly [string, Params])[]): Promise<string | null> => (steps.length ? model.session.tried('office.together', { steps }) : null)

export const only = (values: Params, changed: ReadonlySet<string>): Params => Object.fromEntries(Object.entries(values).filter(([key]) => changed.has(key)))

export const slideWords = (model: Model, index: number): string => `${model.state.view.first + index}  ${model.outline.titles[index] ?? ''}`
