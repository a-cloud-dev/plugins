import { Button, List, Menu, Row, Section, Text, useState } from '@a-cloud/ui'
import { AskName } from './ask.tsx'
import { ListItem } from './fitting.tsx'
import { post, put, remove } from './generated.ts'
import { dateOf, usePlural, useText } from './model.ts'
import { planLines, tried, type Shift } from './plan-lines.ts'
import type { PlanData, ProjectView, Scenario } from './types.ts'

export const AS_PLANNED = 0

type Send = (method: 'post' | 'put' | 'delete', path: string, data: object) => Promise<boolean>

const written = (shifts: Shift[]) => JSON.stringify([...shifts].sort((a, b) => a.id - b.id).map(({ id, start, end }) => [id, start, end]))

const isSame = (one: Shift[], other: Shift[]): boolean => written(one) === written(other)

export function scenarioOf(scenarios: Scenario[], chosen: number, shifts: Shift[]): Scenario | undefined {
  const same = shifts.length === 0 ? [] : scenarios.filter((entry) => isSame(entry.shifts, shifts))
  return same.find((entry) => entry.id === chosen) ?? same.at(-1) ?? scenarios.find((entry) => entry.id === chosen)
}

function outcomeOf(plan: PlanData, projects: ProjectView[], shifts: Shift[]): { end: string; early: number } {
  const roadmap = tried(plan.roadmap, shifts)
  const ends = [...roadmap.epics, ...roadmap.children].flatMap((issue) => (issue.resolved || issue.dueDate === null ? [] : [issue.dueDate]))
  return { end: ends.sort().at(-1) ?? '', early: planLines({ roadmap, projects, sprints: plan.sprints, openOnly: true }).overlaps.length }
}

type ListProps = { shared: boolean; plan: PlanData; projects: ProjectView[]; chosen: number | undefined; onChoose: (scenario: Scenario | null) => void }

export function ScenarioList({ shared, plan, projects, chosen, onChoose }: ListProps) {
  const t = useText()
  const plural = usePlural()
  if (plan.scenarios.length === 0) return null
  const told = (shifts: Shift[]) => {
    const { end, early } = outcomeOf(plan, projects, shifts)
    return [end === '' ? '' : t('prj.scenario.ends', { date: dateOf(end, t) }), early === 0 ? t('prj.scenario.fits') : plural('prj.roadmap.overlaps', early), shifts.length === 0 ? '' : plural('prj.scenario.moved', shifts.length)].filter(Boolean).join(' · ')
  }
  return (
    <Section title={t('prj.scenario.title')} hint={t(shared ? 'prj.scenario.sharedHint' : 'prj.scenario.hint')}>
      <List label={t('prj.scenario.title')}>
        <ListItem title={t('prj.scenario.planned')} meta={told([])} selected={chosen === AS_PLANNED} onPress={() => onChoose(null)} />
        {plan.scenarios.map((scenario) => <ListItem key={scenario.id} title={scenario.name} description={scenario.mine ? undefined : scenario.author || t('prj.deletedUser')} meta={told(scenario.shifts)} selected={chosen === scenario.id} onPress={() => onChoose(scenario)} />)}
      </List>
    </Section>
  )
}

type BarProps = { shifts: Shift[]; scenario: Scenario | undefined; owns: boolean; asked: string; back: string; act: Send; onApply: () => void; onDiscard: () => void }

export function ScenarioBar({ shifts, scenario, owns, asked, back, act, onApply, onDiscard }: BarProps) {
  const t = useText()
  const plural = usePlural()
  const [naming, setNaming] = useState<'new' | 'name' | null>(null)
  const isMine = scenario?.mine ?? false
  const isKept = scenario !== undefined && isSame(scenario.shifts, shifts)
  const path = `/plan/scenarios/${scenario?.id ?? 0}` as const
  const save = async (name: string) => {
    const isNew = naming === 'new' || scenario === undefined
    const saved = await (isNew ? act('post', post('/plan/scenarios'), { scenario: { name, projects: asked, shifts }, back }) : act('put', put(path), { scenario: { name, shifts: naming === 'name' ? scenario.shifts : shifts }, back }))
    if (saved) setNaming(null)
  }
  const choose = (id: string) => {
    if (id === 'remove') void act('delete', remove(path), { back }).then((gone) => (gone ? onDiscard() : undefined))
    else setNaming(id === 'name' ? 'name' : 'new')
  }
  const hint = shifts.length === 0 ? t('prj.plan.tryHint') : isKept ? scenario.name : plural('prj.plan.tried', shifts.length)
  return (
    <Row gap={2} wrap>
      <Text tone="muted">{hint}</Text>
      {shifts.length === 0 ? null : <Button variant="filled" onPress={onApply}>{t('prj.plan.apply')}</Button>}
      {shifts.length === 0 || (scenario !== undefined && (isMine || isKept)) ? null : <Button variant="outlined" onPress={() => setNaming('new')}>{t('prj.scenario.keep')}</Button>}
      {scenario === undefined || !isMine || isKept || shifts.length === 0 ? null : <Button variant="outlined" onPress={() => void save(scenario.name)}>{t('prj.scenario.save', { name: scenario.name })}</Button>}
      {shifts.length === 0 ? null : <Button variant="outlined" onPress={onDiscard}>{t(isKept ? 'prj.scenario.close' : 'prj.plan.discard')}</Button>}
      {scenario === undefined || (!isMine && !owns && shifts.length === 0) ? null : <Menu label={t('prj.more')} icon="more" items={[...(isMine ? [{ id: 'name', icon: 'edit', label: t('prj.scenario.rename') } as const] : []), ...(shifts.length === 0 ? [] : [{ id: 'new', label: t('prj.scenario.keepNew') }]), ...(isMine || owns ? [{ id: 'remove', icon: 'trash', label: t('prj.delete'), danger: true } as const] : [])]} onChoose={choose} />}
      {naming === null ? null : <AskName title={t(naming === 'new' ? 'prj.scenario.keep' : 'prj.scenario.rename')} label={t('prj.scenario.name')} start={naming === 'name' ? scenario?.name : ''} onSave={(name) => void save(name)} onClose={() => setNaming(null)} />}
    </Row>
  )
}
