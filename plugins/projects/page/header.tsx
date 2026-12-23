import { AppHeader, IconButton, Tabs } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { get, put } from './generated.ts'
import { ROLE, useText } from './model.ts'
import type { ProjectView } from './types.ts'

const TABS = ['summary', 'roadmap', 'backlog', 'board', 'calendar', 'issues', 'releases', 'reports', 'settings'] as const

export type ProjectTab = (typeof TABS)[number]

export const isTab = (id: string): boolean => TABS.some((tab) => tab === id)

export function ProjectHeader({ project, active, back }: { project: ProjectView; active: ProjectTab; back: string }) {
  const t = useText()
  const visit = useTurn()
  const boardLabel = t(project.kind === 'scrum' ? 'prj.tab.sprint' : 'prj.tab.board')
  return (
    <AppHeader title={project.name} colour={project.color}>
      <IconButton icon="star" label={t(project.starred ? 'prj.unstar' : 'prj.star')} pressed={project.starred} onPress={() => void visit('put', put(`/projects/${project.key}/star`), { starred: !project.starred, back })} />
      <Tabs
        label={project.name}
        active={active}
        items={[
          { id: 'summary', label: t('prj.tab.summary'), to: get(`/${project.key}/summary`) },
          { id: 'roadmap', label: t('prj.tab.roadmap'), to: get(`/${project.key}/roadmap`) },
          ...(project.kind === 'scrum' ? [{ id: 'backlog', label: t('prj.tab.backlog'), to: get(`/${project.key}/backlog`) }] : []),
          { id: 'board', label: boardLabel, to: get(`/${project.key}/board`) },
          { id: 'calendar', label: t('prj.tab.calendar'), to: get(`/${project.key}/calendar`) },
          { id: 'issues', label: t('prj.tab.issues'), to: get(`/${project.key}/issues`) },
          { id: 'releases', label: t('prj.tab.releases'), to: get(`/${project.key}/releases`) },
          { id: 'reports', label: t('prj.tab.reports'), to: get(`/${project.key}/reports`) },
          ...(project.role >= ROLE.admin ? [{ id: 'settings', label: t('prj.tab.settings'), to: get(`/${project.key}/settings`) }] : []),
        ]}
      />
    </AppHeader>
  )
}
