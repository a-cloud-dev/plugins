import type { Mark } from '@a-cloud/ui'
import { assigneeMark, priorityMark, priorityOf, statusSignal, typeMark } from './model.ts'
import type { Config, IssueRow } from './types.ts'

type Text = (key: string) => string

export function leadingMarks(issue: IssueRow, config: Config, t: Text): Mark[] {
  const type = config.types.find((entry) => entry.id === issue.typeId)
  return [priorityMark(issue.priority, t(priorityOf(issue.priority).key)), { kind: 'text', text: issue.key }, typeMark(type)]
}

export function trailingMarks(issue: IssueRow, config: Config, t: Text): Mark[] {
  const status = config.statuses.find((entry) => entry.id === issue.statusId)
  const parent = issue.parentKey === null ? [] : [{ kind: 'tag', label: issue.parentSummary ?? issue.parentKey } as const]
  const chip = status ? [{ kind: 'chip', label: status.name, signal: statusSignal(status, config.statuses) } as const] : []
  const points = issue.points === null ? [] : [{ kind: 'tag', label: String(issue.points) } as const]
  return [...parent, ...chip, ...points, assigneeMark(issue, t('prj.unassigned'))]
}
