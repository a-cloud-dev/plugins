import { Button, Text } from '@a-cloud/ui'
import { DAY_SECONDS, may, useText } from './model.ts'
import { SprintDialog } from './sprint-dialog.tsx'
import type { Config, IssueRow, ProjectView, Sprint } from './types.ts'

export const mayComplete = (project: ProjectView): boolean => may(project, 'sprints') && !project.archived

export function daysLeft(sprint: Pick<Sprint, 'endsAt'>, t: ReturnType<typeof useText>): string {
  if (sprint.endsAt === null) return ''
  const days = Math.ceil((sprint.endsAt - Date.now() / 1000) / DAY_SECONDS)
  return t(days < 0 ? 'prj.sprint.over' : days === 1 ? 'prj.sprint.left.one' : 'prj.sprint.left.other', { n: Math.abs(days) })
}

export function SprintState({ project, sprint, named, onComplete }: { project: ProjectView; sprint: Sprint; named: boolean; onComplete: () => void }) {
  const t = useText()
  return (
    <>
      <Text tone="muted">{[named ? sprint.name : '', daysLeft(sprint, t)].filter(Boolean).join(' · ')}</Text>
      {mayComplete(project) ? <Button variant="outlined" onPress={onComplete}>{t('prj.sprint.complete')}</Button> : null}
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
