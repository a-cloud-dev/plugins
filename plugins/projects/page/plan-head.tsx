import { MultiSelectField, Row, Spacer, Stack, Tabs } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { get } from './generated.ts'
import { useText } from './model.ts'
import type { ProjectView } from './types.ts'

const TABS = { timeline: '/plan', releases: '/plan/releases', calendar: '/plan/calendar', program: '/plan/program' } as const

export type PlanTab = keyof typeof TABS

export function planAddress(tab: PlanTab, asked: string, more: Record<string, string> = {}) {
  const parts = Object.entries({ projects: asked, ...more }).filter(([, value]) => value !== '')
  return get(`${TABS[tab]}${parts.length === 0 ? '' : '?'}${parts.map(([name, value]) => `${name}=${value}`).join('&')}` as '/plan')
}

export function PlanHead({ active, asked, projects, all }: { active: PlanTab; asked: string; projects: ProjectView[]; all: ProjectView[] }) {
  const t = useText()
  const visit = useTurn()
  const options = all.filter((project) => !project.archived).map((project) => ({ value: project.key, label: project.name }))
  return (
    <Stack gap={2}>
      <Row gap={2} wrap>
        <Tabs label={t('prj.nav.plan')} active={active} onChange={(id) => void visit('get', planAddress(id as PlanTab, asked))} items={[{ id: 'timeline', label: t('prj.tab.roadmap') }, { id: 'releases', label: t('prj.tab.releases') }, { id: 'calendar', label: t('prj.tab.calendar') }, { id: 'program', label: t('prj.program.title') }]} />
        <Spacer />
        <MultiSelectField label={t('prj.nav.projects')} values={projects.map((project) => project.key)} options={options} onChange={(keys) => void visit('get', planAddress(active, keys.join(',')))} />
      </Row>
    </Stack>
  )
}
