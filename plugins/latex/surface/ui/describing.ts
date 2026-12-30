import { select, text as field, textarea, when, type SurfaceField } from '@a-cloud/ui/surface'
import { ChangeSet } from '@codemirror/state'
import { editsFor, FIELDS, isWhole, kindOf, KINDS, madeOf, partFor, shownValue, writtenAt, type Kind } from '../core/entry.ts'
import { isRecord, text } from '../core/fields.ts'
import { doiIn } from '../core/source.ts'
import { said, type Words } from '../core/words.ts'
import { hold, move, spots } from '../editor/spots.ts'
import type { Around } from './around.ts'
import { append, fetched, listsIn } from './sourcing.ts'

type Desk = Pick<Around, 'work' | 'tell'>
type Values = Record<string, string>
type Asked = { title: Words; confirm: Words; values: Values; errors?: Values; isNew: boolean }

export const NEW_SOURCE: Words = ['New source …', 'Neue Quelle …']
const FIRST_LIST: Words = ['sources.bib', 'quellen.bib']
const KIND_NAMES: Record<Kind, Words> = {
  article: ['Article in a journal', 'Artikel in einer Zeitschrift'],
  book: ['Book', 'Buch'],
  incollection: ['Part of a book', 'Beitrag in einem Buch'],
  inproceedings: ['Conference paper', 'Beitrag zu einer Tagung'],
  phdthesis: ['Doctoral thesis', 'Doktorarbeit'],
  mastersthesis: ['Other thesis', 'Andere Abschlussarbeit'],
  techreport: ['Report', 'Bericht'],
  misc: ['Web page or other', 'Webseite oder anderes'],
}
const NAMES: Record<string, Words> = {
  title: ['Title', 'Titel'],
  author: ['Authors, one on each line', 'Verfasst von, je Zeile eine Person'],
  editor: ['Editors, one on each line', 'Herausgegeben von, je Zeile eine Person'],
  year: ['Year', 'Jahr'],
  journal: ['Journal', 'Zeitschrift'],
  booktitle: ['Title of the book', 'Titel des Buches'],
  volume: ['Volume', 'Band'],
  number: ['Number', 'Heft oder Nummer'],
  pages: ['Pages', 'Seiten'],
  publisher: ['Publisher', 'Verlag'],
  address: ['Place', 'Ort'],
  edition: ['Edition', 'Auflage'],
  school: ['University', 'Hochschule'],
  institution: ['Institution', 'Einrichtung'],
  isbn: ['ISBN', 'ISBN'],
  url: ['Address on the web', 'Adresse im Netz'],
  urldate: ['Seen on', 'Gesehen am'],
  note: ['Note', 'Anmerkung'],
}
const EXAMPLES: Record<string, string> = { pages: '12--34', year: '2026', doi: '10.1038/171737a0', author: 'Berg, Lea' }

async function ask({ work }: Desk, { title, confirm, values, errors, isNew }: Asked): Promise<{ values: Values; changed: string[] } | null> {
  const say = (words: Words) => said(words, work.surface.theme.locale)
  const parts: Record<string, SurfaceField<string>> = {}
  const { hasDoi } = work.seen.get()
  const doi = field(isNew && hasDoi ? say(['DOI. It is enough, the rest is fetched', 'DOI. Sie reicht, der Rest wird geholt']) : 'DOI', { value: values.doi ?? '', maxLength: 500, ...(EXAMPLES.doi ? { example: EXAMPLES.doi } : {}) })
  if (isNew) parts.doi = doi
  parts.kind = select(say(['Kind', 'Art']), Object.fromEntries(KINDS.map((kind) => [kind, say(KIND_NAMES[kind])])), { value: values.kind ?? 'article' })
  for (const [name, kinds] of Object.entries(FIELDS)) {
    const more = { value: values[name] ?? '', maxLength: 5000, ...(EXAMPLES[name] ? { example: EXAMPLES[name] } : {}) }
    const one = (name === 'author' || name === 'editor' ? textarea : field)(say(NAMES[name] ?? [name, name]), more)
    parts[name] = kinds ? when({ field: 'kind', is: [...kinds] }, one) : one
  }
  if (!isNew) parts.doi = doi
  const answer: unknown = await work.surface.dialog({ title: say(title), confirm: say(confirm), fields: parts, ...(errors ? { errors } : {}) })
  if (!isRecord(answer) || !isRecord(answer.values)) return null
  return { values: Object.fromEntries(Object.entries(answer.values).map(([name, value]) => [name, text(value)])), changed: Array.isArray(answer.changed) ? answer.changed.map(text) : [] }
}

function wrongIn({ work }: Desk, values: Values): Values | null {
  const say = (words: Words) => said(words, work.surface.theme.locale)
  const wrong = Object.entries(values).flatMap(([name, value]) => (isWhole(value) ? [] : [[name, say(['Every { needs a }', 'Zu jeder { gehört eine }'])]]))
  if (!values.title?.trim() && !(doiIn(values.doi ?? '') && work.seen.get().hasDoi)) wrong.push(['title', say(['A title is needed', 'Ein Titel fehlt'])])
  return wrong.length > 0 ? Object.fromEntries(wrong) : null
}

async function filled(desk: Desk, asked: Asked): Promise<{ values: Values; changed: string[] } | null> {
  const changed = new Set<string>()
  for (let now = asked; ; ) {
    const answer = await ask(desk, now)
    if (!answer) return null
    answer.changed.forEach((name) => changed.add(name))
    const errors = wrongIn(desk, answer.values)
    if (!errors) return { values: answer.values, changed: [...changed] }
    now = { ...asked, values: { ...now.values, ...answer.values }, errors }
  }
}

export async function newSource(desk: Desk, list = listsIn(desk.work)[0]): Promise<string | null> {
  const { work, tell } = desk
  const answer = await filled(desk, { title: ['New source', 'Neue Quelle'], confirm: ['Add', 'Hinzufügen'], values: {}, isNew: true })
  if (!answer) return null
  const { kind = 'misc', ...values } = answer.values
  const doi = doiIn(values.doi ?? '')
  if (doi && !values.title?.trim() && list) {
    let named: string | null = null
    await fetched(desk, doi, (key) => (named = key))
    return named
  }
  const { key, words } = madeOf(kind, values, work.facts().flatMap(({ sources }) => sources.map((one) => one.key)))
  if (list) append(work, list.id, words)
  else {
    const path = said(FIRST_LIST, work.surface.theme.locale)
    work.surface.send('entry', { kind: 'add', path, folder: false, text: words })
    tell(said([`The source is in the new file ${path}. Put \\bibliography{${path.slice(0, -4)}} where the list should stand.`, `Die Quelle steht in der neuen Datei ${path}. Schreib \\bibliography{${path.slice(0, -4)}} dorthin, wo die Liste stehen soll.`], work.surface.theme.locale))
  }
  return key
}

export async function changeSource(desk: Desk, file: string, key: string): Promise<void> {
  const { work, tell } = desk
  const say = (words: Words) => tell(said(words, work.surface.theme.locale))
  const read = () => writtenAt(work.written(file)?.doc.toString() ?? '', key)
  const before = read()
  if (!before) return say(['This source is not written in a way the form can read. Change it in the text.', 'Diese Quelle ist so geschrieben, dass das Formular sie nicht lesen kann. Ändere sie im Text.'])
  const kind = kindOf(before.type)
  const values = Object.fromEntries([...Object.keys(FIELDS), 'doi'].map((name) => [name, shownValue(name, partFor(before, name)?.value ?? '')]))
  const answer = await filled(desk, { title: [`Source ${key}`, `Quelle ${key}`], confirm: ['Save', 'Speichern'], values: { ...values, kind }, isNew: false })
  if (!answer) return
  const now = read()
  const doc = work.written(file)?.doc
  if (!now || !doc) return say(['Somebody has changed this source meanwhile. Nothing was saved.', 'Diese Quelle hat inzwischen jemand geändert. Es wurde nichts gespeichert.'])
  const wanted = Object.fromEntries(answer.changed.flatMap((name) => (name === 'kind' || answer.values[name] === undefined || answer.values[name] === values[name] ? [] : [[name, answer.values[name]]])))
  const type = answer.values.kind === kind ? now.type : (answer.values.kind ?? now.type)
  work.type(file, ChangeSet.of(editsFor(now, type, wanted), doc.length))
}

export async function citeNew(desk: Desk, file: string, at: number): Promise<void> {
  const { work } = desk
  const spot = hold(work, file)
  if (!spot) return
  move(work, file, spot, at)
  const key = await newSource(desk)
  const state = work.written(file)
  const from = state?.field(spots, false)?.get(spot)
  if (key && state && from !== undefined) work.type(file, ChangeSet.of({ from, insert: key }, state.doc.length))
  move(work, file, spot, null)
  work.focus()
}
