import { Callout, Menu, MultiSelectField, Row, Select, Spacer, Stack, Tabs, Text, useState } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import { AskName } from './ask.tsx'
import { get, post, put, remove } from './generated.ts'
import { useText } from './model.ts'
import { ShareWith } from './share-with.tsx'
import type { ProjectView, SavedPlan } from './types.ts'

const TABS = { summary: '/plan/summary', timeline: '/plan', releases: '/plan/releases', calendar: '/plan/calendar', program: '/plan/program', teams: '/plan/teams' } as const

export type PlanTab = keyof typeof TABS

export function planAddress(tab: PlanTab, asked: string, more: Record<string, string> = {}) {
  const parts = Object.entries({ [/^\d+$/.test(asked) ? 'plan' : 'projects']: asked, ...more }).filter(([, value]) => value !== '')
  return get(`${TABS[tab]}${parts.length === 0 ? '' : '?'}${parts.map(([name, value]) => `${name}=${value}`).join('&')}` as '/plan')
}

type HeadProps = { active: PlanTab; asked: string; plans: SavedPlan[]; projects: ProjectView[]; all: ProjectView[] }

export function PlanHead({ active, asked, plans, projects, all }: HeadProps) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const [opened, setOpened] = useState<string | null>(null)
  const saved = plans.find((plan) => String(plan.id) === asked)
  const options = all.filter((project) => !project.archived).map((project) => ({ value: project.key, label: project.name }))
  const path = `/plan/saved/${saved?.id ?? 0}` as const
  const back = planAddress(active, asked)
  const close = () => setOpened(null)
  const show = (next: string) => void visit('get', planAddress(active, next))
  const pick = (keys: string[]) => {
    if (saved?.mine && keys.length > 0) void act('put', put(path), { plan: { projects: keys.join(',') }, back })
    else show(keys.join(','))
  }
  const name = async (given: string) => {
    const done = opened === 'new' ? await act('post', post('/plan/saved'), { plan: { name: given, projects: projects.map((project) => project.key).join(',') }, back }) : await act('put', put(path), { plan: { name: given }, back })
    if (done) close()
  }
  const items = [
    ...(projects.length === 0 ? [] : [{ id: 'new', label: t('prj.saved.new'), icon: 'plus' } as const]),
    ...(saved?.mine ? [{ id: 'rename', label: t('prj.scenario.rename'), icon: 'edit' } as const, { id: 'share', label: t('prj.filter.shareAction'), icon: 'people' } as const, { id: 'remove', label: t('prj.saved.remove'), icon: 'trash', danger: true, separator: true } as const] : []),
  ]
  const choose = (id: string) => (id === 'remove' ? void act('delete', remove(path)) : setOpened(id))
  const labelOf = (plan: SavedPlan) => (plan.mine ? plan.name : `${plan.name} · ${plan.ownerName || t('prj.deletedUser')}`)
  return (
    <Stack gap={2}>
      <Row gap={2} wrap>
        <Tabs label={t('prj.nav.plan')} active={active} onChange={(id) => void visit('get', planAddress(id as PlanTab, asked))} items={[{ id: 'summary', label: t('prj.tab.summary') }, { id: 'timeline', label: t('prj.tab.roadmap') }, { id: 'releases', label: t('prj.tab.releases') }, { id: 'calendar', label: t('prj.tab.calendar') }, { id: 'program', label: t('prj.program.title') }, { id: 'teams', label: t('prj.team.title') }]} />
        <Spacer />
        {plans.length === 0 ? null : <Select compact label={t('prj.nav.plan')} value={saved === undefined ? '' : asked} options={[{ value: '', label: t('prj.saved.free') }, ...plans.map((plan) => ({ value: String(plan.id), label: labelOf(plan) }))]} onChange={show} />}
        {items.length === 0 ? null : <Menu label={t('prj.saved.menu')} icon="more" items={items} onChoose={choose} />}
      </Row>
      <MultiSelectField label={t('prj.nav.projects')} values={projects.map((project) => project.key)} options={options} onChange={pick} />
      {saved?.partial ? <Text tone="muted">{t('prj.saved.partial')}</Text> : null}
      {error === '' || opened !== null ? null : <Callout tone="danger">{error}</Callout>}
      {opened === 'new' || opened === 'rename' ? <AskName title={t(opened === 'new' ? 'prj.saved.new' : 'prj.scenario.rename')} label={t('prj.saved.name')} start={opened === 'rename' ? saved?.name : ''} error={error} onSave={(given) => void name(given)} onClose={close} /> : null}
      {opened === 'share' && saved ? <ShareWith kind="plan" id={saved.id} title={t('prj.saved.shareTitle', { name: saved.name })} hint={t('prj.saved.shareHint')} onClose={close} /> : null}
    </Stack>
  )
}
