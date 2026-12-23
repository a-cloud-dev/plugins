import { priorityOf } from './model.ts'
import { FIELDS } from './suggest.ts'

export const NARROWED = ['status', 'type', 'assignee', 'priority', 'labels'] as const

export type Narrowed = (typeof NARROWED)[number]

export type Query = { chosen: Record<Narrowed, string[]>; words: string; rest: string; order: string }

const ORDER = /(?:^|\s)order\s+by\s+(?:[^"]|"[^"]*")*$/i
const PIECES = /"(?:[^"\\]|\\.)*"|[()]|[^\s()"]+|\s+/g
const VALUE = /"((?:[^"\\]|\\.)*)"|([^\s,()"]+(?:\(\))?)/g
const LOOKS_WRITTEN = new RegExp(`[=~<>()"]|(?:^|\\s)(?:${FIELDS.join('|')})\\s+(?:is|in|not|was|changed)\\b|\\border\\s+by\\b`, 'i')

const none = (): Query['chosen'] => ({ status: [], type: [], assignee: [], priority: [], labels: [] })

function partsOf(filter: string): string[] | null {
  const parts = ['']
  let depth = 0
  for (const piece of filter.match(PIECES) ?? []) {
    if (piece === '(') depth += 1
    if (piece === ')') depth -= 1
    if (depth === 0 && /^or$/i.test(piece)) return null
    if (depth === 0 && /^and$/i.test(piece)) parts.push('')
    else parts[parts.length - 1] += piece
  }
  return parts.map((part) => part.trim()).filter(Boolean)
}

function choiceOf(part: string): [Narrowed, string[]] | null {
  const [, field = '', one, many] = /^(\w+)\s*(?:=\s*([\s\S]+)|\s+in\s*\(([\s\S]*)\))$/i.exec(part) ?? []
  const name = NARROWED.find((entry) => entry === field.toLowerCase())
  const written = many ?? one
  if (name === undefined || written === undefined) return null
  const values = [...written.matchAll(VALUE)].map(([, quoted, plain]) => (quoted === undefined ? plain! : quoted.replace(/\\(.)/g, '$1')))
  return one !== undefined && values.length !== 1 ? null : [name, values]
}

export function readQuery(query: string): Query {
  const order = ORDER.exec(query)?.[0].trim() ?? ''
  const filter = query.replace(ORDER, '').trim()
  const chosen = none()
  if (filter === '' || !LOOKS_WRITTEN.test(filter)) return { chosen, words: filter, rest: '', order }
  const parts = partsOf(filter)
  if (parts === null) return { chosen, words: '', rest: `(${filter})`, order }
  const rest: string[] = []
  let words = ''
  for (const part of parts) {
    const choice = choiceOf(part)
    const text = /^text\s*~\s*"((?:[^"\\]|\\.)*)"$/i.exec(part)?.[1]
    if (choice && chosen[choice[0]].length === 0) chosen[choice[0]] = choice[1]
    else if (text !== undefined && words === '') words = text.replace(/\\(.)/g, '$1')
    else rest.push(part)
  }
  return { chosen, words, rest: rest.join(' AND '), order }
}

const quoted = (value: string) => (/^\w+(?:\(\))?$/.test(value) ? value : `"${value.replace(/["\\]/g, '\\$&')}"`)

function clause(field: Narrowed, values: string[]): string[] {
  if (values.length === 0) return []
  return [values.length === 1 ? `${field} = ${quoted(values[0]!)}` : `${field} IN (${values.map(quoted).join(', ')})`]
}

export function writeQuery({ chosen, words, rest, order }: Query): string {
  const choices = NARROWED.flatMap((field) => clause(field, chosen[field]))
  const alone = choices.length === 0 && rest === ''
  const text = words === '' ? [] : [alone && !LOOKS_WRITTEN.test(words) ? words : `text ~ ${JSON.stringify(words)}`]
  return [[...text, ...(rest === '' ? [] : [rest]), ...choices].join(' AND '), order].filter(Boolean).join(' ')
}

export function narrowed(query: string, parts: [string | null, string | undefined][]): string {
  const read = readQuery(query)
  const added = parts.flatMap(([field, value]) => {
    if (field === null || value === undefined) return []
    if (value === '') return [`${field} is empty`]
    return [`${field} = ${quoted(field === 'priority' ? priorityOf(Number(value)).key.split('.').at(-1)! : value)}`]
  })
  return writeQuery({ ...read, rest: [read.rest, ...added].filter(Boolean).join(' AND ') })
}

export const isWritten = (text: string): boolean => LOOKS_WRITTEN.test(text)
