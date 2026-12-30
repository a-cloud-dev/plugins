import { pairsIn } from '../editor/ahead.ts'

const MONTH = /^(jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]*$/i
const RAW = /^(doi|url|isbn|issn|eprint)$/i
const SMALL = /^(a|an|the|on|of|in|der|die|das|ein|eine|zur|zum)$/i
const MOST_KEY = 40

export const doiIn = (typed: string): string | null => /^(?:https?:\/\/(?:dx\.)?doi\.org\/|doi:\s*)?(10\.[\d.]{4,}\/[^\s"<>\\^`{|}]+)$/i.exec(typed.trim())?.[1] ?? null

const plain = (words: string): string => words.normalize('NFKD').replace(/[^A-Za-z0-9]/g, '').toLowerCase()

export function keyFor(author: string, year: string, title: string): string {
  const first = author.split(/\s+and\s+/)[0] ?? ''
  const name = first.includes(',') ? first.split(',')[0] : first.trim().split(/\s+/).at(-1)
  const word = title.split(/\s+/).find((one) => plain(one) !== '' && !SMALL.test(one))
  return `${(plain(name ?? '') || plain(word ?? '') || 'source').slice(0, MOST_KEY)}${/\d{4}/.exec(year)?.[0] ?? ''}`
}

function isNew(key: string, known: readonly string[]): string {
  const taken = new Set(known.map((one) => one.toLowerCase()))
  if (!taken.has(key)) return key
  for (let at = 1; ; at += 1) {
    const next = `${key}${at < 26 ? String.fromCharCode(97 + at) : `-${at}`}`
    if (!taken.has(next)) return next
  }
}

function fieldsIn(source: string, from: number): [string, string][] | null {
  const pairs = pairsIn(source)
  const fields: [string, string][] = []
  const next = /\s*([A-Za-z][\w-]*)\s*=\s*/y
  for (let at = from; ; ) {
    next.lastIndex = at
    const found = next.exec(source)
    if (!found) return fields
    const start = next.lastIndex
    const sign = source[start]
    const end = sign === '{' ? pairs.get(start) : sign === '"' ? source.indexOf('"', start + 1) : start + (/^[^,}]*/.exec(source.slice(start, start + 100))?.[0].length ?? 0)
    if (end === undefined || end < 0) return null
    fields.push([(found[1] ?? '').toLowerCase(), source.slice(sign === '{' || sign === '"' ? start + 1 : start, end).trim()])
    at = end + (sign === '{' || sign === '"' ? 1 : 0)
    at += /^\s*,?/.exec(source.slice(at, at + 100))?.[0].length ?? 0
  }
}

const cleaned = (name: string, value: string): string =>
  RAW.test(name)
    ? value
    : value
        .replace(/<\/?[a-z][^>]{0,200}>/gi, '')
        .replaceAll('&lt;', '$<$')
        .replaceAll('&gt;', '$>$')
        .replaceAll('&amp;', '&')
        .replace(/(^|[^\\])([&%#])/g, '$1\\$2')
        .replace(/\s+/g, ' ')

export function tidied(source: string, known: readonly string[]): { key: string; words: string } | null {
  const start = /^\s*@([A-Za-z]+)\s*\{[^,]{0,500},/.exec(source)
  const fields = start && fieldsIn(source, start[0].length)
  if (!start || !fields || fields.length === 0) return null
  const all = new Map(fields)
  if (all.has('doi')) all.delete('url')
  const key = isNew(keyFor(all.get('author') ?? all.get('editor') ?? '', all.get('year') ?? all.get('date') ?? '', all.get('title') ?? ''), known)
  const lines = [...all].map(([name, value]) => `  ${name} = ${name === 'month' && MONTH.test(value) ? value.slice(0, 3).toLowerCase() : `{${cleaned(name, value)}}`},`)
  return { key, words: `@${(start[1] ?? 'misc').toLowerCase()}{${key},\n${lines.join('\n')}\n}\n` }
}
