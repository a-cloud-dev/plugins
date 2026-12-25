import type { Params, Session } from '../core/session.ts'
import type { FormSpec } from './FormDialog.tsx'

type Working = { session: Pick<Session, 'tried'> }

export type Making<Model> = (model: Model, params?: Params) => FormSpec | null | Promise<FormSpec | null>

export const send = ({ session }: Working, id: string, params: Params): Promise<string | null> => session.tried(id, params)

export async function sendAll(model: Working, wanted: readonly (readonly [string, Params])[]): Promise<string | null> {
  for (const [id, params] of wanted) {
    const refused = await send(model, id, params)
    if (refused) return refused
  }
  return null
}
