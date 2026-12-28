import type { Change } from './moving.ts'
import type { IssueRow, Status } from './types.ts'

export type Step = { ids: number[]; change: Change; given?: Change }

type Statuses = readonly Pick<Status, 'id' | 'category'>[]

export function reopened(steps: readonly Step[], issues: readonly IssueRow[], statuses: Statuses): number {
  const finished = new Set(issues.filter((issue) => issue.resolved).map((issue) => issue.id))
  const opens = ({ change: { statusId } }: Step) => statusId !== undefined && statuses.find((status) => status.id === statusId)?.category !== 'done'
  return steps.filter(opens).flatMap(({ ids }) => ids.filter((id) => finished.has(id))).length
}

type Patch = NonNullable<Change['patch']>
type Kept = { [Key in keyof Patch]?: (issue: IssueRow) => Patch }

const KEPT: Kept = {
  typeId: ({ typeId }) => ({ typeId }),
  priority: ({ priority }) => ({ priority }),
  assigneeId: ({ assigneeId }) => ({ assigneeId }),
  dueDate: ({ dueDate }) => ({ dueDate }),
  startDate: ({ startDate }) => ({ startDate }),
  points: ({ points }) => ({ points }),
  labels: ({ labels }) => ({ labels }),
  teamId: ({ teamId }) => ({ teamId }),
  securityId: ({ securityId }) => ({ securityId }),
  archived: ({ archived }) => ({ archived }),
}

function patchBefore(patch: Patch, issue: IssueRow): Patch | null {
  const kept = new Map(Object.entries(KEPT))
  let before: Patch = {}
  for (const name of Object.keys(patch)) {
    const read = kept.get(name)
    if (!read) return null
    before = { ...before, ...read(issue) }
  }
  return before
}

function changeBefore({ statusId, sprintId, addLabel, removeLabel, patch, ...rest }: Change, issue: IssueRow): Change | null {
  if (Object.keys(rest).length > 0) return null
  const before = patch && patchBefore(patch, issue)
  if (before === null) return null
  return {
    ...(statusId !== undefined && { statusId: issue.statusId }),
    ...(sprintId !== undefined && { sprintId: issue.sprintId }),
    ...(addLabel !== undefined && !issue.labels.includes(addLabel) && { removeLabel: addLabel }),
    ...(removeLabel !== undefined && issue.labels.includes(removeLabel) && { addLabel: removeLabel }),
    ...(before && { patch: before }),
  }
}

export function undoOf(steps: readonly Step[], issues: readonly IssueRow[], statuses: Statuses): Step[] | null {
  if (reopened(steps, issues, statuses) > 0) return null
  const known = new Map(issues.map((issue) => [issue.id, issue]))
  const back = new Map<string, Step>()
  for (const { ids, change } of steps) {
    for (const id of ids) {
      const issue = known.get(id)
      const before = issue ? changeBefore(change, issue) : null
      if (before === null) return null
      if (Object.keys(before).length === 0) continue
      const key = JSON.stringify([before, change])
      back.set(key, { ids: [...(back.get(key)?.ids ?? []), id], change: before, given: change })
    }
  }
  return back.size === 0 ? null : [...back.values()]
}
