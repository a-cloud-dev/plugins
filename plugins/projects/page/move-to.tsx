import { CommandPicker } from '@a-cloud/ui'
import { useText } from './model.ts'
import type { IssueRow, Sprint } from './types.ts'

const BACKLOG = 'backlog'

type Target = { sprintId: number | null; beforeId?: number; afterId?: number }

type MoveToProps = { issue: IssueRow; issues: IssueRow[]; sprints: Sprint[]; onMove: (to: Target) => void; onClose: () => void }

export function MoveTo({ issue, issues, sprints, onMove, onClose }: MoveToProps) {
  const t = useText()
  const places = [...sprints.map((sprint) => ({ id: String(sprint.id), name: sprint.name })), { id: BACKLOG, name: t('prj.backlog.title') }]
  const here = issue.sprintId === null ? BACKLOG : String(issue.sprintId)
  const options = [
    ...places.filter((place) => place.id !== here).map((place) => ({ id: place.id, label: t('prj.move.into', { where: place.name }) })),
    { id: 'top', label: t('prj.move.top') },
    { id: 'bottom', label: t('prj.move.bottom') },
  ]
  const choose = (id: string) => {
    onClose()
    const mates = issues.filter((entry) => entry.sprintId === issue.sprintId && entry.id !== issue.id)
    if (id === 'top') return onMove({ sprintId: issue.sprintId, beforeId: mates[0]?.id })
    if (id === 'bottom') return onMove({ sprintId: issue.sprintId, afterId: mates.at(-1)?.id })
    onMove({ sprintId: id === BACKLOG ? null : Number(id) })
  }
  return <CommandPicker label={`${t('prj.backlog.move')}: ${issue.key}`} open placeholder={t('prj.move.where')} options={options} onChoose={choose} onClose={onClose} />
}
