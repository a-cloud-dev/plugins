import { AppHeader, IconButton, Select, Tabs, useNarrow } from '@a-cloud/ui'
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
  const isNarrow = useNarrow()
  const isShown = (id: ProjectTab) => (id !== 'backlog' || project.kind === 'scrum') && (id !== 'settings' || project.role >= ROLE.admin)
  const items = TABS.filter(isShown).map((id) => ({ id, label: id === 'board' ? boardLabel : t(`prj.tab.${id}`), to: get(`/${project.key}/${id}`) }))
  const go = (id: string) => {
    const chosen = items.find((item) => item.id === id)
    if (chosen) void visit('get', chosen.to)
  }
  return (
    <AppHeader title={project.name} colour={project.color}>
      <IconButton icon="star" label={t(project.starred ? 'prj.unstar' : 'prj.star')} pressed={project.starred} onPress={() => void visit('put', put(`/projects/${project.key}/star`), { starred: !project.starred, back })} />
      {isNarrow ? <Select compact label={t('prj.phone.views')} value={active} options={items.map(({ id, label }) => ({ value: id, label }))} onChange={go} /> : <Tabs label={project.name} active={active} items={items} />}
    </AppHeader>
  )
}
