import type { Config } from './types.ts'

const FIELDS = ['project', 'key', 'type', 'status', 'statusCategory', 'assignee', 'reporter', 'priority', 'labels', 'component', 'fixVersion', 'sprint', 'text', 'summary', 'description', 'created', 'updated', 'resolved', 'due', 'start', 'resolution', 'parent', 'points', 'watcher', 'flagged']
const WORDS = ['AND', 'OR', 'ORDER BY']
const PEOPLE = ['currentUser()']
const MOST = 6

export type Suggestion = { label: string; text: string }

const quoted = (value: string): string => (/\s/.test(value) ? `"${value}"` : value)

const starts = (candidate: string, typed: string): boolean => candidate.toLowerCase().startsWith(typed.toLowerCase()) && candidate.toLowerCase() !== typed.toLowerCase()

function valuesOf(field: string, config: Config | undefined): string[] {
  const names = (entries: { name: string }[] | undefined) => (entries ?? []).map((entry) => entry.name)
  const known: Record<string, string[]> = {
    status: names(config?.statuses),
    statuscategory: ['To Do', 'In Progress', 'Done'],
    type: names(config?.types),
    issuetype: names(config?.types),
    priority: ['Highest', 'High', 'Medium', 'Low', 'Lowest'],
    sprint: names(config?.sprints),
    fixversion: names(config?.versions.filter((version) => !version.archived)),
    component: names(config?.components),
    assignee: PEOPLE,
    reporter: PEOPLE,
    watcher: PEOPLE,
  }
  return known[field.toLowerCase()] ?? []
}

function inList(text: string, config: Config | undefined): Suggestion[] | null {
  const [, field, inside] = /(\w+)\s+(?:not\s+)?in\s*\(([^)]*)$/i.exec(text) ?? []
  if (field === undefined || inside === undefined) return null
  const cut = inside.lastIndexOf(',') + 1
  const typed = inside.slice(cut).trim().replace(/^"/, '')
  const taken = inside.slice(0, cut).split(',').map((item) => item.trim().replace(/"/g, '').toLowerCase())
  const head = text.slice(0, text.length - inside.length + cut)
  return valuesOf(field, config)
    .filter((candidate) => starts(candidate, typed) && !taken.includes(candidate.toLowerCase()))
    .map((candidate) => ({ label: candidate, text: `${head}${cut > 0 ? ' ' : ''}${quoted(candidate)}` }))
}

function afterOperator(text: string, config: Config | undefined): Suggestion[] | null {
  const [match, field, operator, typed] = /(\w+)\s*(!=|!~|>=|<=|=|~|>|<)\s*"?([^"\s]*)$/.exec(text) ?? []
  if (match === undefined || field === undefined || typed === undefined) return null
  const head = text.slice(0, text.length - match.length)
  return valuesOf(field, config)
    .filter((candidate) => starts(candidate, typed))
    .map((candidate) => ({ label: candidate, text: `${head}${field} ${operator} ${quoted(candidate)} ` }))
}

function words(text: string): Suggestion[] {
  const word = /([A-Za-z]*)$/.exec(text)?.[1] ?? ''
  const head = text.slice(0, text.length - word.length)
  const between = word === '' && /[\w")]\s+$/.test(text)
  const pool = between ? WORDS : word === '' ? [] : [...FIELDS, ...WORDS]
  return pool.filter((candidate) => starts(candidate, word)).map((candidate) => ({ label: candidate, text: `${head}${candidate} ` }))
}

export function suggest(text: string, config?: Config): Suggestion[] {
  return (inList(text, config) ?? afterOperator(text, config) ?? words(text)).slice(0, MOST)
}

const ORDER = /\s*order\s+by\s+[^"]*$/i

export function orderOf(query: string): string {
  return /order\s+by\s+(\w+)(?:\s+(asc|desc))?\s*$/i.exec(query)?.slice(1).filter(Boolean).join(' ') ?? ''
}

export function ordered(query: string, order: string): string {
  const filter = query.replace(ORDER, '').trim()
  return order === '' ? filter : `${filter} ORDER BY ${order}`.trim()
}
