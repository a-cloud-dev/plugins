import { ChangeSet } from '@codemirror/state'
import { said } from '../core/words.ts'
import { brings, loadsIn, withPackage } from '../editor/preamble.ts'
import type { Around } from './around.ts'

export function needs({ work, tell }: Pick<Around, 'work' | 'tell'>, name: string): void {
  const { main: path, isSuggesting } = work.seen.get()
  const main = work.at(path)
  const doc = main && work.written(main.id)?.doc
  if (!main || !doc) return
  const others = work.sources().flatMap((one) => ('text' in one && one.path !== path && /\.(tex|sty|cls)$/i.test(one.path) ? [one.text.toString()] : []))
  if (others.some((source) => !loadsIn(source).some(({ isClass }) => isClass) && brings(source, name))) return
  const change = withPackage(doc.toString(), name)
  if (!change) return
  work.type(main.id, ChangeSet.of({ from: change.at, insert: change.words }, doc.length))
  if (isSuggesting) tell(said([`This needs the package “${name}”. It is suggested in ${path}.`, `Das braucht das Paket „${name}“. Es ist in ${path} vorgeschlagen.`], work.surface.theme.locale))
}
