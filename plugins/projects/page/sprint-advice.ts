import type { IssueRow, IssueType, Sprint, Usual } from './types.ts'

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

export function sharesOfTypes(issues: IssueRow[], types: IssueType[]): string {
  const counts = types.map((type) => ({ name: type.name, count: issues.filter((issue) => issue.typeId === type.id).length })).filter(({ count }) => count > 0)
  if (counts.length < 2) return ''
  const all = counts.reduce((sum, { count }) => sum + count, 0)
  return counts.sort((a, b) => b.count - a.count).map(({ name, count }) => `${name} ${Math.round((count / all) * 100)} %`).join(' · ')
}
