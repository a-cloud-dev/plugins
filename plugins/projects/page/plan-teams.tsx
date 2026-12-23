import { Button, Callout, Empty, Section, Stack, Timeline, useState } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import type { IssueRequest } from './create-issue.tsx'
import { post } from './generated.ts'
import { dayOf, useText } from './model.ts'
import { Panel } from './panel.tsx'
import { planAddress, PlanHead } from './plan-head.tsx'
import { Shell } from './shell.tsx'
import { TeamDialog } from './team-dialog.tsx'
import { loadsOf, weeksFrom } from './team-load.ts'
import { LoadTable } from './team-table.tsx'
import { teamLines } from './team-lines.ts'
import type { Frame, PanelData, Person, PlanData, SavedPlan, Team } from './types.ts'

type PlanTeamsProps = { frame: Frame; plan: PlanData; asked: string; plans: SavedPlan[]; people: Person[]; panel?: PanelData | null }

export function PlanTeams({ frame, plan, asked, plans, people, panel }: PlanTeamsProps) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [opened, setOpened] = useState<Team | 'new' | null>(null)
  const projects = frame.projects.filter((project) => plan.projects.includes(project.id))
  const base = planAddress('teams', asked)
  const beside = (key: string) => planAddress('teams', asked, { issue: key })
  const back = panel ? beside(panel.detail.issue.key) : base
  const today = dayOf(Date.now() / 1000)
  const loads = loadsOf({ roadmap: plan.roadmap, paces: plan.paces, sprints: plan.sprints, today })
  const { rows, links } = teamLines(plan)
  const open = (id: string) => {
    const issue = [...plan.roadmap.epics, ...plan.roadmap.children].find((bar) => String(bar.id) === id)
    if (issue) void visit('get', beside(issue.key))
  }
  const move = ({ id, start, end }: { id: string; start: string; end: string }) => {
    if (/^\d+$/.test(id)) void act('post', post('/plan'), { shifts: [{ id: Number(id), start, end }], back })
  }
  return (
    <Shell frame={frame} title={t('prj.nav.plan')} active="plan" back={back} creating={creating} onCreating={setCreating}>
      <PlanHead active="teams" asked={asked} plans={plans} projects={projects} all={frame.projects} />
      <Stack gap={4}>
        {error === '' ? null : <Callout tone="danger">{error}</Callout>}
        {plan.teams.length === 0 ? (
          <Empty icon="people" title={t('prj.team.empty')} body={t('prj.team.emptyBody')}>
            <Button variant="filled" onPress={() => setOpened('new')}>{t('prj.team.new')}</Button>
          </Empty>
        ) : (
          <>
            <LoadTable plan={plan} loads={loads} weeks={weeksFrom(today)} onOpen={setOpened} onAdd={() => setOpened('new')} />
            {rows.length === 0 ? null : <Section title={t('prj.team.work')}><Timeline label={t('prj.team.work')} column={t('prj.field.team')} scale="month" rows={rows} links={links} onOpen={open} onMove={move} /></Section>}
          </>
        )}
      </Stack>
      {opened === null ? null : <TeamDialog team={opened === 'new' ? null : opened} people={people} back={back} onClose={() => setOpened(null)} />}
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={base} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
