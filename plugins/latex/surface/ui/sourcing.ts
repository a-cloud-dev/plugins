import { ChangeSet } from '@codemirror/state'
import { text } from '../core/fields.ts'
import { tidied } from '../core/source.ts'
import { said, type Words } from '../core/words.ts'
import type { Around } from './around.ts'

export async function fetchSource({ work, tell }: Pick<Around, 'work' | 'tell'>, file: string, doi: string): Promise<void> {
  const say = (words: Words) => tell(said(words, work.surface.theme.locale))
  const name = (key: string) => {
    const doc = work.written(file)?.doc
    const at = doc?.toString().indexOf(doi) ?? -1
    if (doc && at >= 0) work.type(file, ChangeSet.of({ from: at, to: at + doi.length, insert: key }, doc.length))
  }
  const lists = work.seen.get().entries.filter(({ path, kind }) => kind === 'text' && /\.bib$/i.test(path))
  for (const { id } of lists) {
    const words = work.written(id)?.doc.toString() ?? ''
    const at = words.toLowerCase().indexOf(doi.toLowerCase())
    const key = at < 0 ? undefined : [...words.slice(0, at).matchAll(/@\w+\s*\{\s*([^,\s]+)/g)].at(-1)?.[1]
    if (key) return name(key)
  }
  const [list] = lists
  if (!list) return say(['Make a file for the sources first, such as sources.bib.', 'Leg zuerst eine Datei für die Quellen an, zum Beispiel quellen.bib.'])
  const { done, data } = await work.asking.ask('source', { doi })
  if (!done) return
  const known = work.facts().flatMap(({ sources }) => sources.map(({ key }) => key))
  const made = tidied(text(data), known)
  const doc = work.written(list.id)?.doc
  if (!made || !doc) return say(['The answer to this DOI could not be read.', 'Die Antwort zu diesem DOI ließ sich nicht lesen.'])
  const before = doc.length === 0 ? '' : doc.line(doc.lines).length === 0 ? '\n' : '\n\n'
  work.type(list.id, ChangeSet.of({ from: doc.length, insert: `${before}${made.words}` }, doc.length))
  name(made.key)
  say([`${made.key} is in ${list.path} now.`, `${made.key} steht jetzt in ${list.path}.`])
}
