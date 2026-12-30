import type { Text } from '@codemirror/state'

export type Label = { name: string; path: string; line: number }
export type Source = { key: string; title: string; author: string; year: string; path: string; line: number }
export type Heading = { level: number; title: string; line: number }
export type Command = { name: string; arguments: number }
export type Facts = { labels: Label[]; sources: Source[]; headings: Heading[]; commands: Command[]; environments: string[]; packages: string[]; raws: string[]; inputs: { name: string; line: number }[] }

const LEVELS: Record<string, number> = { part: 0, chapter: 1, section: 2, subsection: 3, subsubsection: 4, paragraph: 5, subparagraph: 6, frametitle: 3 }
const HEADING = /\\(part|chapter|section|subsection|subsubsection|paragraph|subparagraph|frametitle)\*?\s*(?:\[[^\]]*\])?\{/g
const FRAME = /\\begin\{frame\}(?:<[^>]*>)?(?:\[[^\]]*\])?\{/g
const COMMAND = /\\(?:re|provide)?newcommand\*?\s*\{?\\([A-Za-z@]+)\}?(?:\[(\d)\])?|\\(?:New|Renew|Provide|Declare)DocumentCommand\s*\{?\\([A-Za-z@]+)\}?\s*\{([^}]*)\}|\\DeclareMathOperator\*?\s*\{?\\([A-Za-z@]+)\}?|\\def\\([A-Za-z@]+)/g
const ENVIRONMENT = /\\(?:newenvironment|newtheorem|NewDocumentEnvironment|newtcolorbox|newtcbtheorem)\*?\s*(?:\[[^\]]*\])?\{([^}]+)\}/g
const PACKAGES = /\\(?:usepackage|RequirePackage|documentclass)\s*(?:\[[^\]]*\])?\{([^}]+)\}/g
const RAWS = /\\(?:lstnewenvironment|DefineVerbatimEnvironment|newminted(?:\[[^\]]*\])?|NewTCBListing|newtcblisting|excludecomment)\s*(?:\[[^\]]*\])?\{([^}]+)\}/g
const INPUT = /\\(?:input|include|subfile)\{([^}]+)\}/g

const held = new WeakMap<Text, Facts>()

const uncommented = (line: string): string => line.replace(/(^|[^\\])((?:\\\\)*)%.*$/, '$1$2')

function braced(line: string, from: number): string {
  let depth = 1
  for (let at = from; at < line.length; at += 1) {
    if (line[at] === '\\') at += 1
    else if (line[at] === '{') depth += 1
    else if (line[at] === '}' && (depth -= 1) === 0) return line.slice(from, at)
  }
  return line.slice(from)
}

const shownTitle = (title: string): string =>
  title
    .replace(/\\label\{[^}]*\}/g, '')
    .replace(/\\(La)?TeX(?![A-Za-z])/g, '$1TeX')
    .replace(/\\[A-Za-z]+\*?\s?/g, '')
    .replace(/\\([#&%_])/g, '$1')
    .replace(/\\[!/-]/g, '')
    .replace(/\\[ ,;:]/g, ' ')
    .replace(/\$/g, '')
    .replace(/[{}~]/g, ' ')
    .replace(/\s+/g, ' ')
    .trim()

function readTex(line: string, number: number, path: string, facts: Facts): void {
  for (const [, name = ''] of line.matchAll(/(?:\\label|\blabel\s*=\s*)\{([^}]+)\}/g)) facts.labels.push({ name, path, line: number })
  for (const found of line.matchAll(HEADING)) facts.headings.push({ level: LEVELS[found[1] ?? ''] ?? 3, title: shownTitle(braced(line, found.index + found[0].length)), line: number })
  for (const found of line.matchAll(FRAME)) facts.headings.push({ level: 3, title: shownTitle(braced(line, found.index + found[0].length)), line: number })
  for (const [, one, count, two, given, three, four] of line.matchAll(COMMAND)) {
    const name = one ?? two ?? three ?? four
    if (name) facts.commands.push({ name, arguments: count ? Number(count) : (given?.match(/[mrR]/g)?.length ?? 0) })
  }
  for (const [, name = ''] of line.matchAll(ENVIRONMENT)) facts.environments.push(name)
  for (const [, names = ''] of line.matchAll(PACKAGES)) facts.packages.push(...names.split(',').map((name) => name.trim()))
  for (const [, name = ''] of line.matchAll(RAWS)) facts.raws.push(name)
  for (const [, name = ''] of line.matchAll(INPUT)) facts.inputs.push({ name, line: number })
}

function readBib(doc: Text, path: string, facts: Facts): void {
  let current: Source | null = null
  let number = 0
  for (const line of doc.iterLines()) {
    number += 1
    const entry = /^\s*@(\w+)\s*[{(]\s*([^,\s]+)\s*,?/.exec(line)
    if (entry && !/^(comment|string|preamble)$/i.test(entry[1] ?? '')) {
      current = { key: entry[2] ?? '', title: '', author: '', year: '', path, line: number }
      facts.sources.push(current)
    }
    if (!current) continue
    for (const [, field = '', value = ''] of line.matchAll(/\b(title|author|year|date)\s*=\s*["{]?(.*?)["}]?\s*(?:,\s*$|[}]\s*$|$)/gi)) {
      const clean = value.replace(/[{}]/g, '')
      if (/title/i.test(field) && !current.title) current.title = clean
      if (/author/i.test(field)) current.author = clean
      if (/year|date/i.test(field)) current.year = clean.slice(0, 4)
    }
  }
}

export function factsOf(path: string, doc: Text): Facts {
  const known = held.get(doc)
  if (known) return known
  const facts: Facts = { labels: [], sources: [], headings: [], commands: [], environments: [], packages: [], raws: [], inputs: [] }
  if (/\.bib$/i.test(path)) readBib(doc, path, facts)
  else if (/\.(tex|ltx|cls|sty|def)$/i.test(path)) {
    let number = 0
    for (const line of doc.iterLines()) {
      number += 1
      if (line.includes('\\') || line.includes('label')) readTex(uncommented(line), number, path, facts)
    }
  }
  held.set(doc, facts)
  return facts
}
