import type { FormSpec } from '../../ui/FormDialog.tsx'
import type { Model } from '../model.ts'
import type { Params } from '../session.ts'

export type Make = (model: Model) => FormSpec | Promise<FormSpec>

export async function send(model: Model, id: string, params: Params): Promise<string | null> {
  model.session.store.set({ refused: null })
  await model.session.run(id, params)
  const { refused } = model.session.store.get()
  model.session.store.set({ refused: null })
  return refused
}

export async function sendAll(model: Model, wanted: readonly (readonly [string, Params])[]): Promise<string | null> {
  for (const [id, params] of wanted) {
    const refused = await send(model, id, params)
    if (refused) return refused
  }
  return null
}
