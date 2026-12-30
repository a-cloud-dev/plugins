import { ChangeSet, Text } from '@codemirror/state'
import { isRecord, text } from '../core/fields.ts'
import { tidied } from '../core/source.ts'
import { said, type Words } from '../core/words.ts'
import type { Workspace } from '../core/workspace.ts'
import type { Elsewhere } from '../editor/completing.ts'
import { factsOf } from '../editor/scan.ts'
import type { Around } from './around.ts'

const NO_LIST: Words = ['Make a file for the sources first, such as sources.bib.', 'Leg zuerst eine Datei für die Quellen an, zum Beispiel quellen.bib.']

const listsIn = (work: Workspace) => work.seen.get().entries.filter(({ path, kind }) => kind === 'text' && /\.bib$/i.test(path))

function append(work: Workspace, list: string, words: string): void {
  const doc = work.written(list)?.doc
  if (!doc) return
  const before = doc.length === 0 ? '' : doc.line(doc.lines).length === 0 ? '\n' : '\n\n'
  work.type(list, ChangeSet.of({ from: doc.length, insert: `${before}${words}` }, doc.length))
}

export async function sourcesElsewhere({ work }: Pick<Around, 'work'>, typed: string): Promise<Elsewhere[]> {
  const { done, data } = await work.asking.ask('sources', { words: typed })
  if (!done || !Array.isArray(data)) return []
  const known = new Set(work.facts().flatMap(({ sources }) => sources.map(({ key }) => key.toLowerCase())))
  return data.flatMap((one: unknown) => {
    if (!isRecord(one)) return []
    const { project, entry } = one
    const words = text(entry)
    const [source] = factsOf('sources.bib', Text.of(words.split(/\r?\n/))).sources
    return source && !known.has(source.key.toLowerCase()) ? [{ ...source, words, project: text(project) }] : []
  })
}

export function bringSource({ work, tell }: Pick<Around, 'work' | 'tell'>, { key, words }: Elsewhere): void {
  const [list] = listsIn(work)
  const { locale } = work.surface.theme
  if (!list) return tell(said(NO_LIST, locale))
  append(work, list.id, `${words}\n`)
  tell(said([`${key} is in ${list.path} now.`, `${key} steht jetzt in ${list.path}.`], locale))
}

export async function fetchSource({ work, tell }: Pick<Around, 'work' | 'tell'>, file: string, doi: string): Promise<void> {
  const say = (words: Words) => tell(said(words, work.surface.theme.locale))
  const name = (key: string) => {
    const doc = work.written(file)?.doc
    const at = doc?.toString().indexOf(doi) ?? -1
    if (doc && at >= 0) work.type(file, ChangeSet.of({ from: at, to: at + doi.length, insert: key }, doc.length))
  }
  const lists = listsIn(work)
  for (const { id } of lists) {
    const words = work.written(id)?.doc.toString() ?? ''
    const at = words.toLowerCase().indexOf(doi.toLowerCase())
    const key = at < 0 ? undefined : [...words.slice(0, at).matchAll(/@\w+\s*\{\s*([^,\s]+)/g)].at(-1)?.[1]
    if (key) return name(key)
  }
  const [list] = lists
  if (!list) return say(NO_LIST)
  const { done, data } = await work.asking.ask('source', { doi })
  if (!done) return
  const known = work.facts().flatMap(({ sources }) => sources.map(({ key }) => key))
  const made = tidied(text(data), known)
  if (!made) return say(['The answer to this DOI could not be read.', 'Die Antwort zu diesem DOI ließ sich nicht lesen.'])
  append(work, list.id, made.words)
  name(made.key)
  say([`${made.key} is in ${list.path} now.`, `${made.key} steht jetzt in ${list.path}.`])
}
