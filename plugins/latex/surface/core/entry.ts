import { pairsIn } from '../editor/ahead.ts'
import { isNew, keyFor, partsIn, RAW, type Part } from './source.ts'

export const KINDS = ['article', 'book', 'incollection', 'inproceedings', 'phdthesis', 'mastersthesis', 'techreport', 'misc'] as const
export type Kind = (typeof KINDS)[number]
export type Edit = { from: number; to?: number; insert?: string }
export type Written = { type: string; from: number; typeEnd: number; first: number; close: number; parts: Part[] }

const ALSO: Record<string, string[]> = { year: ['date'], journal: ['journaltitle'], address: ['location'], school: ['institution'], institution: ['school'] }
const LIKE: Record<string, Kind> = { inbook: 'incollection', conference: 'inproceedings', thesis: 'phdthesis', report: 'techreport', online: 'misc', www: 'misc', electronic: 'misc', booklet: 'book', manual: 'techreport', collection: 'book', proceedings: 'book', mvbook: 'book' }

export const FIELDS: Record<string, readonly Kind[] | null> = {
  title: null, author: null, year: null, journal: ['article'], booktitle: ['incollection', 'inproceedings'], editor: ['incollection', 'inproceedings', 'book'],
  volume: ['article', 'book', 'incollection'], number: ['article', 'techreport'], pages: ['article', 'incollection', 'inproceedings'],
  publisher: ['book', 'incollection', 'inproceedings'], address: ['book', 'incollection'], edition: ['book'], school: ['phdthesis', 'mastersthesis'], institution: ['techreport'],
  isbn: ['book'], url: null, urldate: ['misc'], note: null,
}

export const kindOf = (type: string): Kind => KINDS.find((one) => one === type) ?? LIKE[type] ?? 'misc'

export function writtenAt(list: string, key: string): Written | null {
  const heads = /(?:^|\n)[ \t]*@([A-Za-z]+)(\s*\{\s*)([^,\s{}]+)\s*,/g
  for (const found of list.matchAll(heads)) {
    if (found[3] !== key) continue
    const from = found.index + found[0].indexOf('@') + 1
    const open = list.indexOf('{', from)
    const source = list.slice(0, open) + list.slice(open).replace(/\n(?=\n)/g, ' ')
    const close = pairsIn(source).get(open)
    const parts = partsIn(source, found.index + found[0].length)
    const last = parts?.at(-1)?.next ?? found.index + found[0].length
    if (close === undefined || !parts || list.slice(last, close).trim() !== '') return null
    return { type: (found[1] ?? '').toLowerCase(), from, typeEnd: from + (found[1] ?? '').length, first: found.index + found[0].length, close, parts }
  }
  return null
}

export const partFor = ({ parts }: Written, field: string): Part | undefined => parts.find(({ name }) => name === field) ?? parts.find(({ name }) => ALSO[field]?.includes(name))

export function peopleIn(value: string): string[] {
  const people = ['']
  let depth = 0
  for (const word of value.split(/(\s+)/)) {
    if (depth === 0 && word.toLowerCase() === 'and') people.push('')
    else people[people.length - 1] += word.trim() === '' ? ' ' : word
    depth += (word.match(/\{/g)?.length ?? 0) - (word.match(/\}/g)?.length ?? 0)
  }
  return people.map((one) => one.trim()).filter(Boolean)
}

const isPeople = (field: string): boolean => field === 'author' || field === 'editor'

export function shownValue(field: string, value: string): string {
  if (isPeople(field)) return peopleIn(value).join('\n')
  return RAW.test(field) ? value : value.replace(/\s+/g, ' ').replace(/\\([&%#])/g, '$1')
}

export function storedValue(field: string, shown: string): string {
  const joined = isPeople(field) ? shown.split('\n').map((one) => one.trim()).filter(Boolean).join(' and ') : shown
  const value = joined.replace(/\s+/g, ' ').trim()
  return RAW.test(field) ? value : value.replace(/(^|[^\\])([&%#])/g, '$1\\$2')
}

export function isWhole(value: string): boolean {
  let depth = 0
  for (let at = 0; at < value.length; at += 1) {
    if (value[at] === '\\') at += 1
    else if (value[at] === '{') depth += 1
    else if (value[at] === '}' && (depth -= 1) < 0) return false
  }
  return depth === 0 && !/(^|[^\\])(\\\\)*\\$/.test(value)
}

export function editsFor(written: Written, type: string, wanted: Record<string, string>): Edit[] {
  const edits: Edit[] = type === written.type ? [] : [{ from: written.from, to: written.typeEnd, insert: type }]
  const added: string[] = []
  const gone = new Set<Part>()
  for (const [field, shown] of Object.entries(wanted)) {
    const value = storedValue(field, shown)
    const part = partFor(written, field)
    if (part && value === '') {
      gone.add(part)
      edits.push({ from: part.from, to: part.next })
    } else if (part) edits.push({ from: part.start, to: part.end, insert: `{${value}}` })
    else if (value !== '') added.push(`\n  ${field} = {${value}},`)
  }
  const last = written.parts.at(-1)
  if (added.length === 0) return edits
  const isOpen = last !== undefined && last.next === last.end && !gone.has(last)
  return [...edits, { from: last?.next ?? written.first, insert: `${isOpen ? ',' : ''}${added.join('')}` }]
}

export function madeOf(type: string, wanted: Record<string, string>, known: readonly string[]): { key: string; words: string } {
  const fields = Object.entries(wanted).flatMap(([field, shown]) => {
    const value = storedValue(field, shown)
    return value === '' ? [] : [[field, value] as const]
  })
  const all = new Map(fields)
  const key = isNew(keyFor(all.get('author') ?? all.get('editor') ?? '', all.get('year') ?? '', all.get('title') ?? ''), known)
  return { key, words: `@${type}{${key},\n${fields.map(([field, value]) => `  ${field} = {${value}},`).join('\n')}\n}\n` }
}
