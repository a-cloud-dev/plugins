import type { Mark } from '@a-cloud/ui'
import { decimal, shortDate, USUAL_PRIORITY } from './model.ts'
import type { IssueRow } from './types.ts'

type Text = (key: string) => string

export type Columns = { signs: number; hasEpics: boolean }

export const NOTHING: Mark = { kind: 'text', text: '' }

export const epicOf = (issue: IssueRow): string => issue.parentSummary ?? issue.parentKey ?? ''
export const dueOf = (issue: IssueRow, t: Text): string => (issue.dueDate === null ? '' : shortDate(issue.dueDate, t))
export const pointsOf = (issue: IssueRow, t: Text): string => (issue.points === null ? '–' : decimal(issue.points, t))

const signsOf = (issue: IssueRow): number => (issue.flagged ? 1 : 0) + (issue.securityId === null ? 0 : 1) + (issue.priority === USUAL_PRIORITY ? 0 : 1)

export function columnsFor(issues: readonly IssueRow[]): Columns {
  return {
    signs: issues.reduce((most, issue) => Math.max(most, signsOf(issue)), 0),
    hasEpics: issues.some((issue) => epicOf(issue) !== ''),
  }
}

export const inPlace = (signs: readonly Mark[], places: number): Mark[] => [...Array.from({ length: Math.max(0, places - signs.length) }, () => NOTHING), ...signs]
