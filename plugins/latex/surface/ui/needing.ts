import { ChangeSet } from '@codemirror/state'
import { said } from '../core/words.ts'
import { brings, putIn, withPackage } from '../editor/preamble.ts'
import type { Workspace } from '../core/workspace.ts'
import type { Around } from './around.ts'

function headFiles(work: Workspace, main: string, head: string): string[] {
  const texts = new Map(work.sources().flatMap((one) => ('text' in one ? [[one.path, one.text] as const] : [])))
  const folder = main.slice(0, main.lastIndexOf('/') + 1)
  const seen = new Set([main])
  const sources = [head]
  for (const source of sources) {
    for (const name of putIn(source)) {
      const path = `${folder}${name}`
      const text = texts.get(path)
      if (!text || seen.has(path)) continue
      seen.add(path)
      sources.push(text.toString())
    }
  }
  return sources
}

export function needs({ work, tell }: Pick<Around, 'work' | 'tell'>, name: string): void {
  const { main: path, isSuggesting } = work.seen.get()
  const main = work.at(path)
  const doc = main && work.written(main.id)?.doc
  if (!main || !doc) return
  if (headFiles(work, path, doc.toString()).some((source) => brings(source, name))) return
  const change = withPackage(doc.toString(), name)
  if (!change) return
  work.type(main.id, ChangeSet.of({ from: change.at, insert: change.words }, doc.length))
  if (isSuggesting) tell(said([`This needs the package “${name}”. It is suggested in ${path}.`, `Das braucht das Paket „${name}“. Es ist in ${path} vorgeschlagen.`], work.surface.theme.locale))
}
