import type { Text } from '@codemirror/state'
import { read, type Part } from '../rich/reading.ts'

export type Count = { text: number; headings: number; captions: number; notes: number; formulas: number; signs: number }

const WORD = /[\p{L}\p{N}]+(?:['’\-.][\p{L}\p{N}]+)*/gu
const EMPTY: Count = { text: 0, headings: 0, captions: 0, notes: 0, formulas: 0, signs: 0 }

const wordsIn = (words: string): number => words.match(WORD)?.length ?? 0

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

type Inputs = { name: string }[]

export function reached(main: string, at: (path: string) => { doc: Text; inputs: Inputs } | undefined): Text[] {
  const seen = new Map<string, Text>()
  const go = (path: string): void => {
    const found = seen.has(path) ? undefined : at(path)
    if (!found) return
    seen.set(path, found.doc)
    for (const { name } of found.inputs) go(/\.\w+$/.test(name) ? name : `${name}.tex`)
  }
  go(main)
  return [...seen.values()]
}
