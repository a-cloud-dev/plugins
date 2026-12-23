import type { IssueRow, Sprint, Usual } from './types.ts'

const round = (value: number) => Math.round(value * 10) / 10

export type Advice = { usual: Usual; points: number; verdict: 'fits' | 'room' | 'over'; by: number; unsized: number }

export function adviceFor(sprint: Sprint, issues: IssueRow[], usual: Usual | null | undefined): Advice | null {
  if (!usual || sprint.state !== 'planned') return null
  const held = issues.filter((issue) => issue.sprintId === sprint.id)
  if (held.length === 0) return null
  const points = round(held.reduce((sum, issue) => sum + (issue.points ?? 0), 0))
  const rest = { usual: { ...usual, low: round(usual.low), high: round(usual.high) }, points, unsized: held.filter((issue) => issue.points === null).length }
  if (points < usual.low) return { ...rest, verdict: 'room', by: round(usual.low - points) }
  if (points > usual.high) return { ...rest, verdict: 'over', by: round(points - usual.high) }
  return { ...rest, verdict: 'fits', by: 0 }
}
