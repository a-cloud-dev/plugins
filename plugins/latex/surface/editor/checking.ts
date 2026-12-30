import type { Words } from '../core/words.ts'
import { Ahead } from './ahead.ts'
import type { Facts } from './scan.ts'

export type Finding = { from: number; to: number; words: Words }
type Open = { kind: 'brace' | 'dollar' | 'dollars' | 'inline' | 'block' | 'environment'; name: string; from: number; to: number }

const TOKEN = /\\[A-Za-z@]+\*?|\\[^]|\$\$|[{}$%]|\n[ \t]*(?=\n)/g
const RAW = /^(verbatim|Verbatim|BVerbatim|LVerbatim|lstlisting|minted|comment|filecontents|alltt|luacode|asy|sageblock|pycode)\*?$/
const MATHS = /^(?:equation|align|aligned|alignat|flalign|gather|gathered|multline|split|cases|eqnarray|math|displaymath|array|[pbvBV]?matrix|smallmatrix|dmath)\*?$/
const DEFINING = /^\\(?:(?:re|provide)?newcommand|(?:New|Renew|Provide|Declare)(?:Expandable)?Document(?:Command|Environment)|(?:re)?newenvironment|(?:DeclareRobust|DeclarePairedDelimiter|DeclareMathOperator)\w*|newtcolorbox|newtcbtheorem|newtheorem|[gex]?def|AtBegin\w*|AtEnd\w*|After\w+|Before\w+|tikzset|pgfplotsset|lstset|newcolumntype|titleformat)\*?$/
const LITERAL = /^\\(?:url|href|path|nolinkurl|detokenize)$/
const VERB = /^\\(?:verb|lstinline|mintinline|Verb)\*?$/
const MINT = /^\\mintinline/
const OUTSIDE = new Set(['LastPage', 'VeryLastPage'])
const CITING = /\\(?!citestyle|citesetup|setcite|defcite|citetext)(?:[a-z]{0,20}cite[a-z]{0,20}|Cite[a-z]{0,20}|[A-Z][a-z]{0,20}cite)\*?(?:\[[^\]\n]{0,500}\]){0,2}\{([^{}\n]{1,2000})\}/g
const REFERRING = /\\(?:ref|eqref|pageref|autoref|nameref|[cC]ref|vref)\*?\{([^{}\n]{1,2000})\}/g
const MOST = 200
const MOST_IN_GROUP = 20_000

const never = ({ kind, name, from, to }: Open): Finding => {
  const shown = kind === 'environment' ? `\\begin{${name}}` : name
  return { from, to, words: [`“${shown}” is never closed.`, `„${shown}“ wird nirgends geschlossen.`] }
}

const lonely = (name: string, from: number): Finding => ({ from, to: from + name.length, words: [`“${name}” closes nothing.`, `„${name}“ schließt nichts.`] })

function closedAt(source: string, open: number): number {
  const last = Math.min(source.length, open + MOST_IN_GROUP)
  let depth = 0
  for (let at = open; at < last; at += 1) {
    if (source[at] === '\\') at += 1
    else if (source[at] === '{') depth += 1
    else if (source[at] === '}' && (depth -= 1) === 0) return at + 1
  }
  return -1
}

const NAMED = /^\s*(?:\\[A-Za-z@]+|\\[^])?(?:\s*=?\s*\\[A-Za-z@]+)?(?:\[[^\]]*\]|#+\d|\s)*/
const BETWEEN = /^(?:\s|%[^\n]*\n|\[[^\]]*\])*/

function afterGroups(source: string, from: number): number {
  let at = from + (NAMED.exec(source.slice(from, from + 500))?.[0].length ?? 0)
  let end = at
  for (;;) {
    at += BETWEEN.exec(source.slice(at, at + 2000))?.[0].length ?? 0
    if (source[at] !== '{') return end
    end = closedAt(source, at)
    if (end < 0) return at
    at = end
  }
}

class Checker {
  readonly found: Finding[] = []
  readonly aside: [number, number][] = []
  private readonly source: string
  private readonly raws: ReadonlySet<string>
  private readonly open: Open[] = []
  private readonly isWhole: boolean
  private readonly ahead: Ahead

  constructor(source: string, raws: ReadonlySet<string>) {
    this.source = source
    this.raws = raws
    this.ahead = new Ahead(source)
    this.isWhole = source.includes('\\documentclass')
  }

  get isFormula(): boolean {
    const last = this.open.findLast(({ kind }) => kind !== 'brace')
    return last !== undefined && (last.kind !== 'environment' || MATHS.test(last.name))
  }

  all(): Finding[] {
    TOKEN.lastIndex = 0
    for (let one = TOKEN.exec(this.source); one && this.found.length + this.open.length < MOST; one = TOKEN.exec(this.source)) {
      const next = this.token(one[0], one.index)
      if (next < 0) break
      if (one[0] === '%' || VERB.test(one[0])) this.aside.push([one.index, next])
      TOKEN.lastIndex = Math.max(next, TOKEN.lastIndex)
    }
    return [...this.found, ...this.open.map(never)]
  }

  private token(token: string, at: number): number {
    const { source } = this
    const end = at + token.length
    if (token === '%') return this.ahead.end('\n', end)
    if (token === '{') this.push('brace', '{', at, end)
    else if (token === '}') this.close('brace', '}', at)
    else if (token === '$') this.dollar(at)
    else if (token === '$$') this.dollars(at)
    else if (token === '\\(') this.push('inline', '\\(', at, end)
    else if (token === '\\)') this.close('inline', '\\)', at)
    else if (token === '\\[') this.push('block', '\\[', at, end)
    else if (token === '\\]') this.close('block', '\\]', at)
    else if (token.startsWith('\n')) this.leave(({ kind }) => kind === 'dollar' || kind === 'inline')
    else if (token === '\\begin' || token === '\\end') return this.environment(token, at, end)
    else if (VERB.test(token)) return this.verbal(end, MINT.test(token))
    else if (LITERAL.test(token) && source[end] === '{') return Math.max(end, closedAt(source, end))
    else if (DEFINING.test(token)) return afterGroups(source, end)
    return end
  }

  private verbal(from: number, isMint: boolean): number {
    const start = from + ((isMint ? /^(?:\[[^\]\n]*\])?\{\w+\}/ : /^(?:\[[^\]\n]*\])?/).exec(this.source.slice(from, from + 200))?.[0].length ?? 0)
    const sign = this.source[start] ?? ''
    if (sign === '{') return Math.max(start, closedAt(this.source, start))
    const line = this.ahead.end('\n', start)
    const last = this.source.slice(start + 1, line).indexOf(sign)
    return last < 0 ? line : Math.min(start + last + 2, line)
  }

  private environment(token: string, at: number, end: number): number {
    const name = /^\s*\{([^{}\\#\n]+)\}/.exec(this.source.slice(end, end + 120))
    if (!name) return end
    const after = end + name[0].length
    const shown = name[1] ?? ''
    if (token === '\\end') {
      if (shown === 'document') return this.finish()
      this.close('environment', `\\end{${shown}}`, at, shown)
      return after
    }
    if (RAW.test(shown) || this.raws.has(shown)) {
      const last = this.ahead.find(`\\end{${shown}}`, after)
      if (last >= 0) {
        this.aside.push([after, last])
        return last + shown.length + 6
      }
    }
    if (shown !== 'document' || this.isWhole) this.push('environment', shown, at, after)
    return after
  }

  private finish(): number {
    const start = this.open.findIndex(({ name }) => name === 'document')
    if (start >= 0) this.open.splice(start, 1)
    this.aside.push([TOKEN.lastIndex, this.source.length])
    return -1
  }

  private push(kind: Open['kind'], name: string, from: number, to: number): void {
    this.open.push({ kind, name, from, to })
  }

  private dollar(at: number): void {
    if (this.open.at(-1)?.kind === 'dollar') this.open.pop()
    else this.push('dollar', '$', at, at + 1)
  }

  private dollars(at: number): void {
    const last = this.open.at(-1)?.kind
    if (last === 'dollar') this.open.pop()
    if (last === 'dollar') this.push('dollar', '$', at + 1, at + 2)
    else if (last === 'dollars') this.open.pop()
    else this.push('dollars', '$$', at, at + 2)
  }

  private leave(isLost: (open: Open) => boolean): void {
    for (let last = this.open.at(-1); last && isLost(last); last = this.open.at(-1)) {
      this.found.push(never(last))
      this.open.pop()
    }
  }

  private close(kind: Open['kind'], shown: string, at: number, name = ''): void {
    const start = this.open.findLastIndex((one) => one.kind === kind && (name === '' || one.name === name))
    if (start < 0) return void this.found.push(lonely(shown, at))
    this.found.push(...this.open.splice(start).slice(1).map(never))
  }
}

export function isFormula(before: string): boolean {
  const checker = new Checker(before, new Set())
  checker.all()
  return checker.isFormula
}

export type Known = { labels: ReadonlySet<string> | null; sources: ReadonlySet<string> | null; raws: ReadonlySet<string> }

export function knownIn(facts: readonly Facts[], isWhole: boolean): Known {
  const packages = new Set(facts.flatMap((one) => one.packages))
  const labels = new Set(facts.flatMap((one) => one.labels.map(({ name }) => name)))
  const sources = new Set(facts.flatMap((one) => one.sources.map(({ key }) => key)))
  const isAlone = isWhole && !packages.has('xr') && !packages.has('xr-hyper')
  return { labels: isAlone && labels.size > 0 ? labels : null, sources: isWhole && sources.size > 0 ? sources : null, raws: new Set(facts.flatMap((one) => one.raws)) }
}

function without(source: string, aside: readonly [number, number][]): string {
  const parts: string[] = []
  let at = 0
  for (const [from, to] of aside) {
    parts.push(source.slice(at, from), ' '.repeat(to - from))
    at = to
  }
  return parts.join('') + source.slice(at)
}

function unknownIn(source: string, names: RegExp, known: ReadonlySet<string>, words: (name: string) => Words, most: number): Finding[] {
  const found: Finding[] = []
  const isMade = (name: string): boolean => name.includes(':') && source.includes(`{${name.slice(name.indexOf(':') + 1)}}`)
  for (const one of source.matchAll(names)) {
    let at = one.index + one[0].length - (one[1]?.length ?? 0) - 1
    for (const part of (one[1] ?? '').split(',')) {
      const name = part.trim()
      const from = at + part.indexOf(name)
      at += part.length + 1
      if (name === '' || name === '*' || /[#\\]/.test(name) || known.has(name) || OUTSIDE.has(name) || isMade(name)) continue
      if (found.length >= most) return found
      found.push({ from, to: from + name.length, words: words(name) })
    }
  }
  return found
}

export function checked(source: string, { labels, sources, raws }: Known): Finding[] {
  const checker = new Checker(source, raws)
  const found = checker.all().slice(0, MOST)
  if (found.length === MOST) return found
  const plain = without(source, checker.aside)
  if (sources) found.push(...unknownIn(plain, CITING, sources, (name) => [`There is no source “${name}” in the .bib files.`, `Die Quelle „${name}“ steht in keiner .bib-Datei.`], MOST - found.length))
  if (labels) found.push(...unknownIn(plain, REFERRING, labels, (name) => [`Nothing here has the label “${name}”.`, `Nichts hier hat die Marke „${name}“.`], MOST - found.length))
  return found
}
