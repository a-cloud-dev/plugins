import { snippetCompletion, type Completion, type CompletionContext, type CompletionResult, type CompletionSource } from '@codemirror/autocomplete'
import type { Entry } from '../core/given.ts'
import { CLASSES, ENVIRONMENTS, inside, PACKAGES, PLAIN, TAKING } from './known.ts'
import type { Facts } from './scan.ts'

export type Project = { facts: () => Facts[]; entries: () => readonly Entry[] }

const FEW = 3
const PLACES = ['', '${}', '${}{${}}', '${}{${}}{${}}']

const command = (name: string, count: number, boost = 0): Completion =>
  count === 0 ? { label: `\\${name}`, type: 'keyword', boost } : snippetCompletion(`\\${name}{${PLACES[Math.min(count, PLACES.length - 1)]}}`, { label: `\\${name}`, detail: '{}'.repeat(count), type: 'keyword', boost })

const COMMANDS: Completion[] = [
  snippetCompletion('\\begin{${name}}\n\t${}\n\\end{${name}}', { label: '\\begin', detail: '{…}', type: 'keyword', boost: 2 }),
  { label: '\\end', type: 'keyword' },
  ...PLAIN.map((name) => command(name, 0)),
  ...TAKING.map(([name, count]) => command(name, count, 1)),
]

const environment = (name: string): Completion => snippetCompletion(`${name}}\n\t${inside(name)}\n\\end{${name}}`, { label: name, type: 'type' })

const REFERENCES = /\\(?:[A-Za-z]*ref|hyperref)\*?(?:\[[^\]]*\])?\{([^}]*)$/
const CITATIONS = /\\[A-Za-z]*[cC]ite[A-Za-z]*\*?(?:\[[^\]]*\]){0,2}\{([^}]*)$/
const PICTURES = /\\(?:includegraphics|includepdf)\*?(?:\[[^\]]*\])?\{([^}]*)$/
const TEXTS = /\\(?:input|include|subfile|includeonly)\{([^}]*)$/
const SOURCES = /\\(?:addbibresource|bibliography)(?:\[[^\]]*\])?\{([^}]*)$/
const LISTINGS = /\\(?:lstinputlisting|verbatiminput)(?:\[[^\]]*\])?\{([^}]*)$/
const OPENING = /\\begin\{([^}]*)$/
const CLOSING = /\\end\{([^}]*)$/
const LOADING = /\\(?:usepackage|RequirePackage)(?:\[[^\]]*\])?\{([^}]*)$/
const CLASS = /\\documentclass(?:\[[^\]]*\])?\{([^}]*)$/

const unique = (options: readonly Completion[]): Completion[] => [...new Map(options.map((option) => [option.label, option])).values()]
const texts = (names: readonly string[], type: string): Completion[] => names.map((label) => ({ label, type }))

function openEnvironments(before: string): string[] {
  const open: string[] = []
  for (const [, way, name = ''] of before.matchAll(/\\(begin|end)\{([^}]+)\}/g)) {
    if (way === 'begin') open.push(name)
    else if (open.at(-1) === name) open.pop()
  }
  return open.reverse()
}

export function completing({ facts, entries }: Project): CompletionSource {
  const paths = (wanted: RegExp, bare: RegExp | null): Completion[] => entries().flatMap(({ path, kind }) => (kind !== 'folder' && wanted.test(path) ? [{ label: bare ? path.replace(bare, '') : path, type: 'text' }] : []))
  const inBraces: [RegExp, (context: CompletionContext) => Completion[]][] = [
    [REFERENCES, () => facts().flatMap(({ labels }) => labels.map(({ name, path, line }) => ({ label: name, detail: `${path}:${line}`, type: 'variable' })))],
    [CITATIONS, () => facts().flatMap(({ sources }) => sources.map(({ key, title, author, year }) => ({ label: key, detail: [author.split(' and ')[0], year].filter(Boolean).join(' '), info: title, type: 'constant' })))],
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
    for (const [shape, options] of inBraces) {
      const found = shape.exec(before)
      if (!found) continue
      const typed = (found[1] ?? '').split(',').at(-1)?.trimStart() ?? ''
      const hasEnd = shape === OPENING && line.text[context.pos - line.from] === '}'
      const [from, to] = [context.pos - typed.length, hasEnd ? context.pos + 1 : undefined]
      return { from, ...(to === undefined ? {} : { to }), options: unique(options(context)), validFor: /^[^{},\\]*$/ }
    }
    const typed = /\\[A-Za-z@]*$/.exec(before)
    if (!typed || (typed[0].length < FEW - 1 && !context.explicit && typed[0] !== '\\')) return null
    if (/(?:^|[^\\])(?:\\\\)+$/.test(before)) return null
    const own = facts().flatMap(({ commands }) => commands.map(({ name, arguments: count }) => command(name, count, 3)))
    return { from: context.pos - typed[0].length, options: unique([...COMMANDS, ...own]), validFor: /^\\[A-Za-z@]*$/ }
  }
}
