import type { FormSpec } from '../../ui/FormDialog.tsx'
import type { Model } from '../model.ts'
import type { Params } from '../../core/session.ts'

export type Make = (model: Model, params?: Params) => FormSpec | null | Promise<FormSpec | null>

export const send = (model: Model, id: string, params: Params): Promise<string | null> => model.session.tried(id, params)

export async function sendAll(model: Model, wanted: readonly (readonly [string, Params])[]): Promise<string | null> {
  for (const [id, params] of wanted) {
    const refused = await send(model, id, params)
    if (refused) return refused
  }
  return null
}
