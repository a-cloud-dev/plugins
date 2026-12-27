import { DAY_SECONDS } from './model.ts'
import type { IssueRow, IssueType } from './types.ts'

export type Choice = { people: string[]; types: string[]; epics: string[]; labels: string[]; recent: boolean }

type Option = { value: string; label: string }
export type Options = { people: Option[]; types: Option[]; epics: Option[]; labels: Option[] }

const SIGNS = { people: 'u', types: 't', epics: 'e', labels: 'l' } as const
const RECENT = 'recent'

type Kind = keyof typeof SIGNS
const KINDS = Object.keys(SIGNS) as Kind[]

export function writtenOf(choice: Choice): string {
  const parts = KINDS.flatMap((kind) => choice[kind].map((value) => `${SIGNS[kind]}:${encodeURIComponent(value)}`))
  return [...parts, ...(choice.recent ? [RECENT] : [])].join(',')
}

function decoded(value: string): string {
  try {
    return decodeURIComponent(value)
  } catch {
    return value
  }
}

export function choiceOf(written: string): Choice {
  const parts = written.split(',')
  const of = (kind: Kind) => parts.filter((part) => part.startsWith(`${SIGNS[kind]}:`)).map((part) => decoded(part.slice(2)))
  return { people: of('people'), types: of('types'), epics: of('epics'), labels: of('labels'), recent: parts.includes(RECENT) }
}

export const countOf = (choice: Choice): number => KINDS.reduce((sum, kind) => sum + choice[kind].length, choice.recent ? 1 : 0)

const typeName = (types: IssueType[], issue: IssueRow): string => types.find((type) => type.id === issue.typeId)?.name ?? ''

export function optionsOf(issues: IssueRow[], types: IssueType[]): Options {
  const listed = (entries: [string, string][]) => [...new Map(entries)].map(([value, label]) => ({ value, label })).sort((a, b) => a.label.localeCompare(b.label))
  return {
    people: listed(issues.map((issue) => [issue.assigneeId ?? '', issue.assigneeName ?? ''])),
    types: listed(issues.map((issue) => [typeName(types, issue), typeName(types, issue)])),
    epics: listed(issues.flatMap((issue) => (issue.parentKey === null ? [] : [[issue.parentKey, (issue.parentSummary ?? issue.parentKey).slice(0, 200)]]))),
    labels: listed(issues.flatMap((issue) => issue.labels.map((label): [string, string] => [label, label]))),
  }
}

export function quickly(issues: IssueRow[], types: IssueType[], text: string, choice: Choice): IssueRow[] {
  const words = text.trim().toLowerCase()
  const since = Date.now() / 1000 - DAY_SECONDS
  const fits = (chosen: string[], values: string[]) => chosen.length === 0 || values.some((value) => chosen.includes(value))
  return issues.filter(
    (issue) =>
      fits(choice.people, [issue.assigneeId ?? '']) &&
      fits(choice.types, [typeName(types, issue)]) &&
      fits(choice.epics, [issue.parentKey ?? '']) &&
      fits(choice.labels, issue.labels) &&
      (!choice.recent || issue.updatedAt > since) &&
      (words === '' || issue.summary.toLowerCase().includes(words) || issue.key.toLowerCase().includes(words)),
  )
}
