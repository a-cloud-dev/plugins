import { Text } from '@codemirror/state'
import { factsOf, uncommented } from '../editor/scan.ts'
import { read, type Part } from '../rich/reading.ts'

export type Count = { text: number; headings: number; captions: number; notes: number; formulas: number; signs: number }

const WORD = /[\p{L}\p{N}]+(?:['’\-.][\p{L}\p{N}]+)*/gu
const EMPTY: Count = { text: 0, headings: 0, captions: 0, notes: 0, formulas: 0, signs: 0 }

const wordsIn = (words: string): number => words.match(WORD)?.length ?? 0

export const wordsOf = ({ text, headings, captions, notes }: Count): number => text + headings + captions + notes

export function sum(counts: readonly Count[]): Count {
  return counts.reduce((all, one) => ({ text: all.text + one.text, headings: all.headings + one.headings, captions: all.captions + one.captions, notes: all.notes + one.notes, formulas: all.formulas + one.formulas, signs: all.signs + one.signs }), EMPTY)
}

function plain(source: string, parts: readonly Part[], from: number, to: number, first = 0): string {
  let words = ''
  let at = from
  for (let turn = first; turn < parts.length; turn += 1) {
    const part = parts[turn]
    if (!part || part.from >= to) break
    if (part.from < at) continue
    if ('inner' in part) {
      words += `${source.slice(at, part.from)}${part.kind === 'mark' ? '' : ' '}`
      at = part.inner[0]
      if (part.kind !== 'mark') at = part.to
      continue
    }
    words += source.slice(at, part.from) + (part.kind === 'sign' ? part.shown : ' ')
    at = part.to
  }
  return (words + source.slice(at, to))
    .replace(/\\(?:begin|end)\{[^}]{0,500}\}/g, ' ')
    .replace(/\\[A-Za-z@]+\*?(?:\[[^\]]{0,500}\])*/g, ' ')
    .replace(/[{}]/g, '')
}

function cells(source: string): string {
  return source.replace(/^\\begin\{[^}]{0,500}\}(?:\{[^}]{0,500}\})*/, ' ').replace(/\\end\{[^}]{0,500}\}$/, ' ').replaceAll('&', ' ')
}

export function count(source: string): Count {
  const parts = read(source)
  const inner = (kind: 'heading' | 'caption' | 'note') => parts.flatMap((part, at) => (part.kind === kind ? [wordsIn(plain(source, parts, ...part.inner, at + 1))] : [])).reduce((all, one) => all + one, 0)
  const body = plain(source, parts, 0, source.length)
  const tables = parts.flatMap((part) => (part.kind === 'table' ? [cells(source.slice(part.from, part.to))] : [])).map((words) => plain(words, read(words), 0, words.length))
  const all = [body, ...tables].join(' ')
  return { text: wordsIn(all), headings: inner('heading'), captions: inner('caption'), notes: inner('note'), formulas: parts.filter(({ kind }) => kind === 'formula').length, signs: all.replace(/\s+/g, ' ').trim().length }
}

const INPUT = /\\(?:input|include|subfile)\{([^}]{1,500})\}/g
const OFF = /^\s*%\s*TC:ignore\b/i
const ON = /^\s*%\s*TC:endignore\b/i

export function flow(main: string, at: (path: string) => Text | undefined): string {
  const seen = new Set<string>()
  const go = (path: string): string => {
    const doc = seen.has(path) ? undefined : at(path)
    if (!doc) return ''
    seen.add(path)
    const lines: string[] = []
    let isOff = false
    for (const line of doc.iterLines()) {
      if (OFF.test(line)) isOff = true
      if (!isOff) lines.push(line.includes('\\') ? uncommented(line).replace(INPUT, (_, name: string) => go(/\.\w+$/.test(name) ? name : `${name}.tex`)) : line)
      if (ON.test(line)) isOff = false
    }
    return lines.join('\n')
  }
  return go(main)
}

export type Section = { title: string; count: Count }

export function sections(source: string): Section[] {
  const lines = source.split('\n')
  const { headings } = factsOf('all.tex', Text.of(lines))
  const least = headings.reduce((level, one) => Math.min(level, one.level), Infinity)
  const tops = headings.filter(({ level }) => level === least)
  const part = (title: string, from: number, to?: number): Section => ({ title, count: count(lines.slice(from, to).join('\n')) })
  const first = part('', 0, tops[0] && tops[0].line - 1)
  const rest = tops.map(({ title, line }, at) => part(title || '…', line - 1, tops[at + 1] && (tops[at + 1]?.line ?? 1) - 1))
  return first.count.signs > 0 || rest.length === 0 ? [first, ...rest] : rest
}
