import { pickedCompletion, snippet, snippetCompletion, type Completion, type CompletionContext, type CompletionResult, type CompletionSource } from '@codemirror/autocomplete'
import type { EditorView } from '@codemirror/view'
import { doiIn } from '../core/source.ts'
import type { Entry } from '../core/given.ts'
import { CLASSES, ENVIRONMENTS, inside, PACKAGES, PLAIN, TAKING } from './known.ts'
import type { Facts, Source } from './scan.ts'

export type Elsewhere = Source & { words: string; project: string }
export type Sourcing = { fetch: (file: string, doi: string, at: number) => void; elsewhere: (typed: string) => Promise<Elsewhere[]>; bring: (source: Elsewhere) => void; create: (file: string, at: number) => void; label: () => string }
export type Project = { facts: () => Facts[]; entries: () => readonly Entry[]; file?: string; hasDoi?: () => boolean; sourcing?: () => Sourcing | null }

const FEW = 3
const REST_MS = 200
const PLACES = ['', '${}', '${}{${}}', '${}{${}}{${}}']

const command = (name: string, count: number, boost = 0): Completion =>
  count === 0 ? { label: `\\${name}`, type: 'keyword', boost } : snippetCompletion(`\\${name}{${PLACES[Math.min(count, PLACES.length - 1)]}}`, { label: `\\${name}`, detail: '{}'.repeat(count), type: 'keyword', boost })

const COMMANDS: Completion[] = [
  snippetCompletion('\\begin{${name}}\n\t${}\n\\end{${name}}', { label: '\\begin', detail: '{…}', type: 'keyword', boost: 2 }),
  { label: '\\end', type: 'keyword' },
  ...PLAIN.map((name) => command(name, 0)),
  ...TAKING.map(([name, count]) => command(name, count, 1)),
]

const MOST_AHEAD = 2000

function isClosed(ahead: string): boolean {
  let [hasWord, hasGap] = [false, false]
  for (const sign of ahead) {
    if (sign === '}') return true
    if (sign === '{' || sign === '\\') return false
    if (sign === ',') [hasWord, hasGap] = [false, false]
    else if (/\s/.test(sign)) hasGap = hasWord
    else if (hasGap) return false
    else hasWord = true
  }
  return false
}

export function choose(view: Pick<EditorView, 'state' | 'dispatch'>, completion: Completion, words: string, from: number, to: number): void {
  const insert = isClosed(view.state.sliceDoc(to, to + MOST_AHEAD)) ? words : `${words}}`
  view.dispatch({ changes: { from, to, insert }, selection: { anchor: from + insert.length }, scrollIntoView: true, userEvent: 'input.complete', annotations: pickedCompletion.of(completion) })
}

const choosing =
  (words: string, then?: (from: number) => void): NonNullable<Completion['apply']> =>
  (view, completion, from, to) => {
    choose(view, completion, words, from, to)
    then?.(from)
  }

const environment = (name: string): Completion => ({
  label: name,
  type: 'type',
  apply: (view, completion, from, to) => snippet(`${name}}\n\t${inside(name)}\n\\end{${name}}`)(view, completion, from, view.state.sliceDoc(to, to + 1) === '}' ? to + 1 : to),
})

const REFERENCES = /\\(?:[A-Za-z]*ref|hyperref)\*?(?:\[[^\]]{0,500}\])?\{([^}]{0,5000})$/
const CITATIONS = /\\[A-Za-z]*[cC]ite[A-Za-z]*\*?(?:\[[^\]]{0,500}\]){0,2}\{([^}]{0,5000})$/
const PICTURES = /\\(?:includegraphics|includepdf)\*?(?:\[[^\]]{0,500}\])?\{([^}]{0,5000})$/
const TEXTS = /\\(?:input|include|subfile|includeonly)\{([^}]{0,5000})$/
const SOURCES = /\\(?:addbibresource|bibliography)(?:\[[^\]]{0,500}\])?\{([^}]{0,5000})$/
const LISTINGS = /\\(?:lstinputlisting|verbatiminput)(?:\[[^\]]{0,500}\])?\{([^}]{0,5000})$/
const OPENING = /\\begin\{([^}]{0,5000})$/
const CLOSING = /\\end\{([^}]{0,5000})$/
const LOADING = /\\(?:usepackage|RequirePackage)(?:\[[^\]]{0,500}\])?\{([^}]{0,5000})$/
const CLASS = /\\documentclass(?:\[[^\]]{0,500}\])?\{([^}]{0,5000})$/

const unique = (options: readonly Completion[]): Completion[] => [...new Map(options.map((option) => [option.label, option])).values()]
const texts = (names: readonly string[], type: string): Completion[] => names.map((label) => ({ label, type }))

function openEnvironments(before: string): string[] {
  const open: string[] = []
  for (const [, way, name = ''] of before.matchAll(/\\(begin|end)\{([^}]{1,500})\}/g)) {
    if (way === 'begin') open.push(name)
    else if (open.at(-1) === name) open.pop()
  }
  return open.reverse()
}

const folded = (words: string): string => words.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

export function sourcesFor(typed: string, sources: readonly Source[]): Completion[] {
  const words = folded(typed).split(/\s+/).filter(Boolean)
  const found = sources.flatMap(({ key, title, author, year }) => {
    const all = folded([key, author, title, year].join(' '))
    if (!words.every((word) => all.includes(word))) return []
    const start = folded(key).startsWith(folded(typed)) ? 0 : 1
    return [{ start, option: { label: key, detail: [author.split(' and ')[0], year].filter(Boolean).join(' '), info: title, type: 'constant', apply: choosing(key) } }]
  })
  return unique(found.sort((one, other) => one.start - other.start).map(({ option }) => option))
}

function fetched(typed: string, project: Project): Completion[] {
  const doi = doiIn(typed)
  const { file } = project
  const sourcing = project.hasDoi?.() ? project.sourcing?.() : null
  if (!doi || !file || !sourcing) return []
  return [{ label: doi, detail: 'doi.org', type: 'constant', apply: choosing(doi, (at) => sourcing.fetch(file, doi, at)) }]
}

function created({ file, sourcing }: Project): Completion[] {
  const given = sourcing?.()
  return file && given ? [{ label: given.label(), type: 'type', apply: choosing('', (at) => given.create(file, at)) }] : []
}

const citedIn = ({ state, pos }: CompletionContext): string | null => {
  const line = state.doc.lineAt(pos)
  const cited = CITATIONS.exec(line.text.slice(0, pos - line.from))
  return cited ? ((cited[1] ?? '').split(',').at(-1)?.trimStart() ?? '') : null
}

export function completingElsewhere(project: Project): CompletionSource {
  return async (context) => {
    const typed = citedIn(context)
    const sourcing = project.sourcing?.()
    if (typed === null || typed.trim().length < FEW || doiIn(typed) || !sourcing) return null
    await new Promise((resolve) => setTimeout(resolve, REST_MS))
    const found = context.aborted ? [] : await sourcing.elsewhere(typed)
    const options = found.map((source): Completion => ({
      label: source.key,
      detail: [source.author.split(' and ')[0], source.year, `· ${source.project}`].filter(Boolean).join(' '),
      info: source.title,
      type: 'constant',
      apply: choosing(source.key, () => sourcing.bring(source)),
    }))
    return { from: context.pos - typed.length, options, filter: false }
  }
}

export function completing(project: Project): CompletionSource {
  const { facts, entries } = project
  const paths = (wanted: RegExp, bare: RegExp | null): Completion[] => entries().flatMap(({ path, kind }) => (kind !== 'folder' && wanted.test(path) ? [{ label: bare ? path.replace(bare, '') : path, type: 'text' }] : []))
  const inBraces: [RegExp, (context: CompletionContext) => Completion[]][] = [
    [REFERENCES, () => facts().flatMap(({ labels }) => labels.map(({ name, path, line }) => ({ label: name, detail: `${path}:${line}`, type: 'variable' })))],
    [PICTURES, () => paths(/\.(png|jpe?g|pdf|eps)$/i, null)],
    [TEXTS, () => paths(/\.tex$/i, /\.tex$/i)],
    [SOURCES, () => paths(/\.bib$/i, null)],
    [LISTINGS, () => paths(/./, null)],
    [OPENING, () => [...ENVIRONMENTS, ...facts().flatMap(({ environments }) => environments)].map(environment)],
    [CLOSING, ({ state, pos }) => openEnvironments(state.sliceDoc(0, state.doc.lineAt(pos).from) + state.sliceDoc(state.doc.lineAt(pos).from, pos).replace(CLOSING, '')).map((label, at) => ({ label, type: 'type', boost: -at }))],
    [LOADING, () => texts([...PACKAGES, ...entries().flatMap(({ path }) => (/^[^/]+\.sty$/.test(path) ? [path.slice(0, -4)] : []))], 'namespace')],
    [CLASS, () => texts([...CLASSES, ...entries().flatMap(({ path }) => (/^[^/]+\.cls$/.test(path) ? [path.slice(0, -4)] : []))], 'namespace')],
  ]
  return (context: CompletionContext): CompletionResult | null => {
    const line = context.state.doc.lineAt(context.pos)
    const before = line.text.slice(0, context.pos - line.from)
    const cited = citedIn(context)
    if (cited !== null) {
      const typed = cited
      return { from: context.pos - typed.length, options: [...fetched(typed, project), ...sourcesFor(typed, facts().flatMap(({ sources }) => sources)), ...created(project)], filter: false }
    }
    for (const [shape, options] of inBraces) {
      const found = shape.exec(before)
      if (!found) continue
      const typed = (found[1] ?? '').split(',').at(-1)?.trimStart() ?? ''
      return { from: context.pos - typed.length, options: unique(options(context)).map((option) => ({ apply: choosing(option.label), ...option })), validFor: /^[^{},\\]*$/ }
    }
    const typed = /\\[A-Za-z@]*$/.exec(before)
    if (!typed || (typed[0].length < FEW - 1 && !context.explicit && typed[0] !== '\\')) return null
    if (/(?:^|[^\\])(?:\\\\)+$/.test(before)) return null
    const own = facts().flatMap(({ commands }) => commands.map(({ name, arguments: count }) => command(name, count, 3)))
    return { from: context.pos - typed[0].length, options: unique([...COMMANDS, ...own]), validFor: /^\\[A-Za-z@]*$/ }
  }
}
