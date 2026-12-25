import { RESOLUTIONS } from './model.ts'
import type { Config } from './types.ts'

export const FIELDS = ['project', 'key', 'type', 'status', 'statusCategory', 'assignee', 'reporter', 'priority', 'labels', 'component', 'fixVersion', 'affectedVersion', 'sprint', 'text', 'summary', 'description', 'created', 'updated', 'resolved', 'due', 'start', 'resolution', 'parent', 'points', 'watcher', 'flagged', 'archived', 'comment', 'voter', 'level', 'team', 'pullRequest', 'build', 'branch', 'commit', 'issueLinkType', 'filter', 'originalEstimate', 'remainingEstimate', 'timeSpent', 'workRatio', 'worklogDate', 'worklogAuthor', 'worklogComment', 'watchers', 'votes', 'attachments', 'lastViewed', 'hierarchyLevel', 'statusCategoryChangedDate']
const LINKS = ['blocks', 'is blocked by', 'relates to', 'duplicates', 'is duplicated by', 'clones', 'is cloned by']
const WORDS = ['AND', 'OR', 'ORDER BY']
const PEOPLE = ['currentUser()']
const DATES = ['startOfDay()', 'endOfDay()', 'startOfWeek()', 'endOfWeek()', 'startOfMonth()', 'endOfMonth()', 'startOfYear()', 'endOfYear()', 'now()']
const ISSUES = ['linkedIssues(', 'childIssuesOf(', 'updatedBy(', 'watchedIssues()', 'votedIssues()', 'issueHistory()']
const RELATIONS = ['=', '!=', 'IN (', 'IS EMPTY', 'IS NOT EMPTY', 'WAS', 'CHANGED']
const MOST = 6

export type Suggestion = { label: string; text: string }

const quoted = (value: string): string => (/\s/.test(value) && !value.endsWith('(') ? `"${value}"` : value)

const starts = (candidate: string, typed: string): boolean => candidate.toLowerCase().startsWith(typed.toLowerCase()) && candidate.toLowerCase() !== typed.toLowerCase()

export type Known = { project: string[]; status: string[]; kind: string[]; sprint: string[]; labels: string[]; people: string[]; team?: string[] }

export type Source = { config?: Config; known?: Known }

function valuesOf(field: string, { config, known: seen }: Source): string[] {
  const names = (entries: { name: string }[] | undefined) => (entries ?? []).map((entry) => entry.name)
  const types = [...(seen?.kind ?? names(config?.types)), 'standardIssueTypes()', 'subTaskIssueTypes()']
  const versions = names(config?.versions.filter((version) => !version.archived)).concat('releasedVersions()', 'unreleasedVersions()', 'latestReleasedVersion()', 'earliestUnreleasedVersion()')
  const known: Record<string, string[]> = {
    project: [...(seen?.project ?? []), 'projectsLeadByUser()', 'projectsWhereUserHasRole('],
    labels: seen?.labels ?? [],
    status: seen?.status ?? names(config?.statuses),
    statuscategory: ['To Do', 'In Progress', 'Done'],
    type: types,
    issuetype: types,
    priority: ['Highest', 'High', 'Medium', 'Low', 'Lowest'],
    sprint: [...(seen?.sprint ?? names(config?.sprints)), 'openSprints()', 'futureSprints()', 'closedSprints()'],
    fixversion: versions,
    affectedversion: versions,
    resolution: [...RESOLUTIONS, 'Unresolved'],
    component: [...names(config?.components), 'componentsLeadByUser()'],
    issuelinktype: LINKS,
    worklogauthor: PEOPLE,
    worklogdate: DATES,
    lastviewed: DATES,
    statuscategorychangeddate: DATES,
    level: names(config?.security),
    assignee: [...PEOPLE, 'EMPTY', ...(seen?.people ?? [])],
    reporter: [...PEOPLE, ...(seen?.people ?? [])],
    watcher: PEOPLE,
    voter: PEOPLE,
    pullrequest: ['open', 'draft', 'merged', 'closed'],
    build: ['running', 'passed', 'failed', 'stopped'],
    team: seen?.team ?? [],
    key: ISSUES,
    issue: ISSUES,
    created: DATES,
    updated: DATES,
    resolved: DATES,
    due: DATES,
    start: DATES,
  }
  const name = field.replace(/"/g, '').toLowerCase()
  const own = config?.fields.find((entry) => entry.name.toLowerCase() === name)
  return known[name] ?? (own?.kind === 'number' ? [] : own?.options) ?? []
}

function inList(text: string, source: Source): Suggestion[] | null {
  const [, field, inside] = /(\w+|"[^"]+")\s+(?:was\s+)?(?:not\s+)?in\s*\(([^)]*)$/i.exec(text) ?? []
  if (field === undefined || inside === undefined) return null
  const cut = inside.lastIndexOf(',') + 1
  const typed = inside.slice(cut).trim().replace(/^"/, '')
  const taken = inside.slice(0, cut).split(',').map((item) => item.trim().replace(/"/g, '').toLowerCase())
  const head = text.slice(0, text.length - inside.length + cut)
  return valuesOf(field, source)
    .filter((candidate) => starts(candidate, typed) && !taken.includes(candidate.toLowerCase()))
    .map((candidate) => ({ label: candidate, text: `${head}${cut > 0 ? ' ' : ''}${quoted(candidate)}` }))
}

function afterOperator(text: string, source: Source): Suggestion[] | null {
  const [match, field, operator, typed] = /(\w+|"[^"]+")\s*(!=|!~|>=|<=|=|~|>|<|\bwas not\b|\bwas\b|\bchanged to\b|\bchanged from\b)\s*"?([^"\s]*)$/i.exec(text) ?? []
  if (match === undefined || field === undefined || typed === undefined) return null
  const head = text.slice(0, text.length - match.length)
  return valuesOf(field, source)
    .filter((candidate) => starts(candidate, typed))
    .map((candidate) => ({ label: candidate, text: `${head}${field} ${operator} ${quoted(candidate)} ` }))
}

function words(text: string, source: Source): Suggestion[] {
  const word = /([A-Za-z]*)$/.exec(text)?.[1] ?? ''
  const head = text.slice(0, text.length - word.length)
  const between = word === '' && /[\w")]\s+$/.test(text)
  const isField = /(?:^|\(|\b(?:and|or|not)\s)\s*(?:\w+|"[^"]+")\s+$/i.test(text) && !/\b(?:and|or|not)\s+$/i.test(text)
  const own = (source.config?.fields ?? []).map((entry) => quoted(entry.name))
  const pool = isField ? RELATIONS : between ? WORDS : word === '' ? [] : [...FIELDS, ...own, ...WORDS]
  return pool.filter((candidate) => starts(candidate, word)).map((candidate) => ({ label: candidate, text: `${head}${candidate} ` }))
}

export function suggest(text: string, source: Source = {}): Suggestion[] {
  return (inList(text, source) ?? afterOperator(text, source) ?? words(text, source)).slice(0, MOST)
}

const STARTERS: { key: string; text: string }[] = [
  { key: 'mine', text: 'assignee = currentUser() AND statusCategory != Done ORDER BY priority DESC ' },
  { key: 'recent', text: 'updated >= -7d ORDER BY updated DESC ' },
]

export function starters(t: (key: string) => string): Suggestion[] {
  return STARTERS.map(({ key, text }) => ({ label: t(`prj.query.start.${key}`), text }))
}

const ORDER = /\s*order\s+by\s+(?:[^"]|"[^"]*")*$/i

export function orderOf(query: string): string {
  return /order\s+by\s+(\w+|"[^"]+")(?:\s+(asc|desc))?\s*$/i.exec(query)?.slice(1).filter(Boolean).join(' ') ?? ''
}

export function ordered(query: string, order: string): string {
  const filter = query.replace(ORDER, '').trim()
  return order === '' ? filter : `${filter} ORDER BY ${order}`.trim()
}
