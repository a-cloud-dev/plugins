import type { Mark } from '@a-cloud/ui'
import { decimal, shortDate, USUAL_PRIORITY } from './model.ts'
import type { IssueRow, Status } from './types.ts'

const GROUPS: readonly (readonly [number, string])[] = [
  [252, 'ijl'], [270, ' I'], [304, '!,.:;\''], [340, 'f`{}|\\'], [369, '()[]/t'], [398, 'r'], [415, '1'], [465, '-_"^'], [500, '–'], [523, '*?'],
  [541, 's'], [558, 'kz'], [566, 'avxyäJ'], [577, 'cL'], [588, 'eF7'], [603, 'EhnouöüP5'], [619, 'bdgpq238'], [633, '69ßS'], [646, '0$&#4RZTB'], [667, '+<=>~'],
  [698, 'KVXY'], [722, 'ADÄ'], [735, 'CGHUÜ'], [767, 'NOQÖ'], [829, 'w'], [900, 'Mm…'], [1000, 'W@%'],
]
const WIDTHS = new Map(GROUPS.flatMap(([width, letters]) => [...letters].map((letter) => [letter, width] as const)))
const USUAL = 600
const WIDE = { letter: '\u2007', width: 646 }
const THIN = { letter: '\u200a', width: 63 }
const TAG_EDGE = 1833
const SIGN_WIDTH = 1700
const MOST = { epic: 11_000, status: 9_000 }

export const widthOf = (text: string): number => [...text].reduce((sum, letter) => sum + (WIDTHS.get(letter) ?? USUAL), 0)

function space(width: number): string {
  const wide = Math.max(0, Math.floor(width / WIDE.width))
  return WIDE.letter.repeat(wide) + THIN.letter.repeat(Math.max(0, Math.round((width - wide * WIDE.width) / THIN.width)))
}

function cut(text: string, width: number): string {
  if (widthOf(text) <= width) return text
  const letters = [...text]
  while (letters.length > 0 && widthOf(`${letters.join('')}…`) > width) letters.pop()
  return `${letters.join('').trimEnd()}…`
}

export function filled(text: string, width: number): string {
  const short = cut(text, width)
  return short + space(width - widthOf(short))
}

export function padded(mark: Extract<Mark, { kind: 'chip' | 'tag' }>, width: number): Mark[] {
  const label = cut(mark.label, width)
  return [{ ...mark, label }, { kind: 'text', text: space(width - widthOf(label)) }]
}

type Text = (key: string) => string

export type Columns = { signs: number; key: number; epic: number; status: number; due: number; points: number }

export const epicOf = (issue: IssueRow): string => issue.parentSummary ?? issue.parentKey ?? ''
export const dueOf = (issue: IssueRow, t: Text): string => (issue.dueDate === null ? '' : shortDate(issue.dueDate, t))
export const pointsOf = (issue: IssueRow, t: Text): string => (issue.points === null ? '–' : decimal(issue.points, t))

const signsOf = (issue: IssueRow): number => (issue.flagged ? 1 : 0) + (issue.securityId === null ? 0 : 1) + (issue.priority === USUAL_PRIORITY ? 0 : 1)

export function columnsFor(issues: readonly IssueRow[], statuses: readonly Status[], t: Text): Columns {
  const used = new Set(issues.map((issue) => issue.statusId))
  const longest = (texts: string[]) => texts.reduce((most, text) => Math.max(most, widthOf(text)), 0)
  return {
    signs: issues.reduce((most, issue) => Math.max(most, signsOf(issue)), 0),
    key: longest(issues.map((issue) => issue.key)),
    epic: Math.min(MOST.epic, longest(issues.map(epicOf))),
    status: Math.min(MOST.status, longest(statuses.filter((status) => used.has(status.id)).map((status) => status.name))),
    due: longest(issues.map((issue) => dueOf(issue, t))),
    points: longest(issues.map((issue) => pointsOf(issue, t))),
  }
}

export const inPlace = (signs: readonly Mark[], places: number): Mark[] => [...Array.from({ length: Math.max(0, places - signs.length) }, (): Mark => ({ kind: 'text', text: space(SIGN_WIDTH) })), ...signs]

export function gap(width: number): Mark[] {
  return width === 0 ? [] : [{ kind: 'text', text: space(width + TAG_EDGE) }, { kind: 'text', text: '' }]
}

export const atEnd = (text: string, width: number): string => space(width - widthOf(text)) + text
