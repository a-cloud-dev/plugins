import { Button, Text, useState } from '@a-cloud/ui'
import { DAY_SECONDS, may, useText } from './model.ts'
import { SprintDialog } from './sprint-dialog.tsx'
import type { Config, IssueRow, ProjectView, Sprint } from './types.ts'

type SprintStateProps = { project: ProjectView; config: Config; sprint: Sprint; issues: IssueRow[]; back: string; named: boolean }

export function SprintState({ project, config, sprint, issues, back, named }: SprintStateProps) {
  const t = useText()
  const [completing, setCompleting] = useState(false)
  const days = sprint.endsAt === null ? null : Math.ceil((sprint.endsAt - Date.now() / 1000) / DAY_SECONDS)
  const left = days === null ? '' : t(days < 0 ? 'prj.sprint.over' : days === 1 ? 'prj.sprint.left.one' : 'prj.sprint.left.other', { n: Math.abs(days) })
  const own = issues.filter((issue) => issue.sprintId === sprint.id)
  const done = own.filter((issue) => issue.resolved).length
  return (
    <>
      <Text tone="muted">{[named ? sprint.name : '', left].filter(Boolean).join(' · ')}</Text>
      {may(project, 'sprints') && !project.archived ? <Button variant="outlined" onPress={() => setCompleting(true)}>{t('prj.sprint.complete')}</Button> : null}
      {completing ? (
        <SprintDialog
          asked={{ kind: 'complete', sprint }}
          others={config.sprints.filter((entry) => entry.id !== sprint.id && entry.state !== 'closed')}
          running={[]}
          counts={{ done, open: own.length - done }}
          path={`/${project.key}/sprints`}
          back={back}
          onClose={() => setCompleting(false)}
        />
      ) : null}
    </>
  )
}
