import { AppHeader, IconButton, Menu, Row, Spacer, Tabs, useNarrow } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { get, put } from './generated.ts'
import { ROLE, useText } from './model.ts'
import type { ProjectView } from './types.ts'

const DAILY = ['board', 'backlog', 'issues', 'calendar'] as const
const TABS = [...DAILY, 'summary', 'roadmap', 'releases', 'reports', 'settings'] as const

type ProjectTab = (typeof TABS)[number]

export const isTab = (id: string): boolean => TABS.some((tab) => tab === id)

export function ProjectHeader({ project, active, back }: { project: ProjectView; active: ProjectTab; back: string }) {
  const t = useText()
  const visit = useTurn()
  const boardLabel = t(project.kind === 'scrum' ? 'prj.tab.sprint' : 'prj.tab.board')
  const isNarrow = useNarrow()
  const isShown = (id: ProjectTab) => (id !== 'backlog' || project.kind === 'scrum') && (id !== 'settings' || project.role >= ROLE.admin)
  const items = TABS.filter(isShown).map((id) => ({ id, label: id === 'board' ? boardLabel : t(`prj.tab.${id}`), to: get(`/${project.key}/${id}`) }))
  const isTabbed = (id: ProjectTab) => id === active || DAILY.some((daily) => daily === id)
  const rest = items.filter((item) => !isTabbed(item.id))
  const go = (id: string) => {
    const chosen = items.find((item) => item.id === id)
    if (chosen) void visit('get', chosen.to)
  }
  const star = () => void visit('put', put(`/projects/${project.key}/star`), { starred: !project.starred, back })
  const starring = t(project.starred ? 'prj.unstar' : 'prj.star')
  if (isNarrow) {
    const views = items.map(({ id, label }) => ({ id, label, checked: id === active }))
    return (
      <AppHeader title={project.name} colour={project.color}>
        <Row gap={2}>
          <Menu label={items.find((item) => item.id === active)?.label ?? t('prj.phone.views')} items={[...views, { id: 'star', label: starring, icon: 'star', separator: true }]} onChoose={(id) => (id === 'star' ? star() : go(id))} />
        </Row>
      </AppHeader>
    )
  }
  return (
    <AppHeader title={project.name} colour={project.color}>
      <Row gap={2}>
        <Tabs label={project.name} active={active} items={items.filter((item) => isTabbed(item.id))} />
        <Menu label={t('prj.more')} items={rest.map(({ id, label }) => ({ id, label }))} onChoose={go} />
      </Row>
      <Spacer />
      <IconButton icon="star" label={starring} pressed={project.starred} onPress={star} />
    </AppHeader>
  )
}
