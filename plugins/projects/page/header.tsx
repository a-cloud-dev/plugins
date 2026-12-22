import { AppHeader, IconButton, Tabs, useVisit } from '@a-cloud/ui'
import { get, put } from './generated.ts'
import { useText } from './model.ts'
import type { ProjectView } from './types.ts'

export type ProjectTab = 'backlog' | 'board' | 'issues'

export function ProjectHeader({ project, active, back }: { project: ProjectView; active: ProjectTab; back: string }) {
  const t = useText()
  const visit = useVisit()
  const boardLabel = t(project.kind === 'scrum' ? 'prj.tab.sprint' : 'prj.tab.board')
  return (
    <AppHeader title={project.name} colour={project.color}>
      <IconButton icon="star" label={t(project.starred ? 'prj.unstar' : 'prj.star')} pressed={project.starred} onPress={() => void visit('put', put(`/projects/${project.key}/star`), { starred: !project.starred, back })} />
      <Tabs
        label={project.name}
        active={active}
        items={[
          ...(project.kind === 'scrum' ? [{ id: 'backlog', label: t('prj.tab.backlog'), to: get(`/${project.key}/backlog`) }] : []),
          { id: 'board', label: boardLabel, to: get(`/${project.key}/board`) },
        ]}
      />
    </AppHeader>
  )
}
