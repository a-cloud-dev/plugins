import { Button, Text } from '@a-cloud/ui'
import { DAY_SECONDS, dayOf, localDay, may, useText } from './model.ts'
import { SprintDialog } from './sprint-dialog.tsx'
import type { Config, IssueRow, ProjectView, Sprint } from './types.ts'

export const mayComplete = (project: ProjectView): boolean => may(project, 'sprints') && !project.archived

const NEAR_DAYS = 1

function daysUntil({ endsAt }: Pick<Sprint, 'endsAt'>): number | null {
  return endsAt === null ? null : Math.round((Date.parse(dayOf(endsAt)) - Date.parse(localDay())) / 1000 / DAY_SECONDS)
}

export const isEnding = (sprint: Pick<Sprint, 'endsAt'>): boolean => (daysUntil(sprint) ?? 0) <= NEAR_DAYS

export function daysLeft(sprint: Pick<Sprint, 'endsAt'>, t: ReturnType<typeof useText>): string {
  const days = daysUntil(sprint)
  if (days === null) return ''
  if (days === 0) return t('prj.sprint.left.none')
  return t(days < 0 ? 'prj.sprint.over' : days === 1 ? 'prj.sprint.left.one' : 'prj.sprint.left.other', { n: Math.abs(days) })
}

export function SprintState({ project, sprint, named, onComplete }: { project: ProjectView; sprint: Sprint; named: boolean; onComplete: () => void }) {
  const t = useText()
  return (
    <>
      <Text tone="muted">{[named ? sprint.name : '', daysLeft(sprint, t)].filter(Boolean).join(' · ')}</Text>
      {mayComplete(project) && isEnding(sprint) ? <Button variant="outlined" onPress={onComplete}>{t('prj.sprint.complete')}</Button> : null}
    </>
  )
}

type CompleteProps = { project: ProjectView; config: Config; sprint: Sprint; issues: IssueRow[]; back: string; onClose: () => void }

export function CompleteSprint({ project, config, sprint, issues, back, onClose }: CompleteProps) {
  const own = issues.filter((issue) => issue.sprintId === sprint.id)
  const done = own.filter((issue) => issue.resolved).length
  return (
    <SprintDialog
      asked={{ kind: 'complete', sprint }}
      others={config.sprints.filter((entry) => entry.id !== sprint.id && entry.state !== 'closed')}
      running={[]}
      counts={{ done, open: own.length - done }}
      path={`/${project.key}/sprints`}
      back={back}
      onClose={onClose}
    />
  )
}
