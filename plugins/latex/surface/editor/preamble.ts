import { Ahead } from './ahead.ts'

const TOKEN = /%[^\n]*|\\[A-Za-z@]+\*?|\\[^]|[{}]/g
const OPENING = /^(?:\s|%[^\n]*(?:\n|$))*/
const PUT_IN = /^\s*\{([^{}\n]{1,400})\}/
const PUT_IN_BARE = /^\s+([^\s{}\\%]{1,400})/
const RAW = /^(?:filecontents|verbatim|Verbatim|lstlisting|minted|comment)\*?$/
const NO_CONDITION = /^\\(?:iff|if(?!(?:defined|csname)$)(?:thenelse|toggle|bool|def|undef|cs\w+|numcomp|strequal|strempty|blank)[a-z]*)$/

const BRINGS: Record<string, readonly string[]> = {
  amssymb: ['acmart', 'beamer', 'cas-sc', 'cas-dc', 'newtx', 'newtxmath', 'newpx', 'newpxmath', 'txfonts', 'unicode-math', 'fontsetup'],
  amsmath: ['amsart', 'amsbook', 'amsproc', 'acmart', 'achemso', 'beamer', 'cas-sc', 'cas-dc', 'mathtools', 'empheq', 'physics', 'nicematrix', 'breqn', 'newtx', 'newtxmath', 'newpx', 'newpxmath', 'txfonts', 'unicode-math', 'fontsetup'],
  graphicx: ['acmart', 'achemso', 'beamer', 'cas-sc', 'cas-dc', 'elsarticle', 'moderncv', 'mathtools', 'empheq', 'tikz', 'svg', 'nicematrix', 'breqn', 'tcolorbox', 'pdfpages'],
  hyperref: ['acmart', 'beamer', 'cas-sc', 'cas-dc', 'mnras', 'moderncv', 'tufte-handout'],
}

const LATER: Record<string, readonly string[]> = { amsmath: ['cleveref', 'mathspec'], hyperref: ['cleveref'] }

const MOST_IN_GROUP = 20_000
const MOST_UNREAD = 50

type Load = { names: string[]; from: number; to: number; isClass: boolean; isFree: boolean }

const past = (source: string, at: number): number => at + (OPENING.exec(source.slice(at, at + 2000))?.[0].length ?? 0)

function groupEnd(source: string, from: number, sign: ']' | '}'): number {
  const last = from + MOST_IN_GROUP
  let depth = 0
  const inner = sign === ']' ? /%[^\n]*|\\[^]|[{}\]]/g : /%[^\n]*|\\[^]|[{}]/g
  inner.lastIndex = from + 1
  for (let one = inner.exec(source); one && one.index < last; one = inner.exec(source)) {
    if (one[0] === sign && depth === 0) return one.index + 1
    if (one[0] === '{') depth += 1
    else if (one[0] === '}') depth -= 1
  }
  return -1
}

function loadAt(source: string, from: number): Pick<Load, 'names' | 'to'> | null {
  let at = past(source, from)
  if (source[at] === '[') {
    const end = groupEnd(source, at, ']')
    if (end < 0) return null
    at = past(source, end)
  }
  if (source[at] !== '{') return null
  const to = groupEnd(source, at, '}')
  if (to < 0) return null
  const names = source.slice(at + 1, to - 1).replace(/%[^\n]*/g, '').split(',').map((name) => name.trim()).filter(Boolean)
  const next = source.slice(to).search(/\S/)
  const last = next >= 0 && source[to + next] === '[' ? groupEnd(source, to + next, ']') : -1
  return { names, to: last < 0 ? to : last }
}

function rawEnd(source: string, from: number, ahead: Ahead): number {
  const name = /^\s*\{([^{}]+)\}/.exec(source.slice(from, from + 100))?.[1] ?? ''
  if (name === 'document') return source.length
  const end = RAW.test(name) ? ahead.find(`\\end{${name}}`, from) : -1
  return end < 0 ? from : end
}

function headOf(source: string): { loads: Load[]; files: string[] } {
  const loads: Load[] = []
  const files: string[] = []
  let unread = 0
  const ahead = new Ahead(source)
  let [depth, conditions] = [0, 0]
  let at = 0
  for (;;) {
    TOKEN.lastIndex = at
    const one = TOKEN.exec(source)
    if (!one || unread > MOST_UNREAD) return { loads, files }
    const [word] = one
    at = TOKEN.lastIndex
    if (word === '{') depth += 1
    else if (word === '}') depth -= 1
    else if (word === '\\begin') at = rawEnd(source, at, ahead)
    else if (word === '\\newif') at = past(source, at) + 1
    else if (word === '\\fi') conditions -= 1
    else if (word.startsWith('\\if') && !NO_CONDITION.test(word)) conditions += 1
    else if (/^\\(?:usepackage|RequirePackage|documentclass|LoadClass)$/.test(word)) {
      const load = loadAt(source, at)
      if (!load) {
        unread += 1
        continue
      }
      loads.push({ ...load, from: one.index, isClass: word === '\\documentclass', isFree: depth === 0 && conditions === 0 })
      at = load.to
    } else if (/^\\(?:input|include|subfile)$/.test(word)) {
      const rest = source.slice(at, at + 500)
      const name = (PUT_IN.exec(rest) ?? (word === '\\input' ? PUT_IN_BARE.exec(rest) : null))?.[1]?.trim()
      if (name) files.push(name)
    }
  }
}

export const loadsIn = (source: string): Load[] => headOf(source).loads

export function putIn(source: string): string[] {
  const { loads, files } = headOf(source)
  const packages = loads.flatMap(({ names, isClass }) => names.map((name) => `${name}.${isClass ? 'cls' : 'sty'}`))
  return [...packages, ...files.map((name) => (/\.\w+$/.test(name) ? name : `${name}.tex`))].map((name) => name.replace(/^\.\//, ''))
}

export const brings = (source: string, name: string): boolean => loadsIn(source).some(({ names }) => names.some((one) => one === name || (BRINGS[name] ?? []).includes(one)))

export function withPackage(source: string, name: string): { at: number; words: string } | null {
  if (brings(source, name)) return null
  const loads = loadsIn(source)
  const first = loads.findIndex(({ isClass }) => isClass)
  const last = first < 0 ? undefined : loads.slice(first).findLast(({ isFree }) => isFree)
  if (!last) return null
  const later = loads.find(({ names, isFree }) => isFree && names.some((one) => LATER[name]?.includes(one)))
  if (later) return { at: later.from, words: `\\usepackage{${name}}\n` }
  const words = `\\usepackage{${name}}`
  const end = source.indexOf('\n', last.to)
  const rest = source.slice(last.to, end < 0 ? source.length : end)
  if (!/^\s*(?:%.*)?$/.test(rest)) return { at: last.to, words: `\n${words}\n` }
  return end < 0 ? { at: source.length, words: `\n${words}` } : { at: end + 1, words: `${words}\n` }
}
