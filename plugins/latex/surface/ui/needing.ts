import { ChangeSet } from '@codemirror/state'
import type { Workspace } from '../core/workspace.ts'
import { packageChange } from '../editor/inserting.ts'

export function needs(work: Workspace, name: string): void {
  const main = work.at(work.seen.get().main)
  const doc = main && work.text(main.id)
  if (!main || !doc) return
  const hasIt = work.sources().some((one) => 'text' in one && /\.(tex|sty|cls)$/i.test(one.path) && packageChange(one.text.toString(), name) === null)
  const change = hasIt ? null : packageChange(doc.toString(), name)
  if (change) work.write(main.id, ChangeSet.of({ from: change.at, insert: change.words }, doc.length))
}
