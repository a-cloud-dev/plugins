import { Callout, Empty, Row, Stack, Text, ToggleChip, useRemember, useState, type ComponentProps } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import type { IssueRequest } from './create-issue.tsx'
import { Board } from './fitting.tsx'
import { post } from './generated.ts'
import { ROLE, usePlural, useText } from './model.ts'
import { useNarrowing } from './finding.ts'
import { Panel } from './panel.tsx'
import { planAddress, PlanHead } from './plan-head.tsx'
import { cardsOf, columnsOf, isLate, iterationsOf, lanesOf, waitsOf } from './program-board.ts'
import { Shell } from './shell.tsx'
import type { Config, Frame, PanelData, ProgramData, SavedPlan } from './types.ts'

type Move = Parameters<NonNullable<ComponentProps<'Board'>['onMove']>>[0]

type PlanProgramProps = { frame: Frame; projects: number[]; asked: string; plans: SavedPlan[]; config: Pick<Config, 'types' | 'statuses'>; program: ProgramData; panel?: PanelData | null }

export function PlanProgram({ frame, projects, asked, plans, config, program, panel }: PlanProgramProps) {
  const t = useText()
  const plural = usePlural()
  const visit = useTurn()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [refused, setRefused] = useState('')
  const [text, setText] = useState('')
  const [linked, setLinked] = useRemember(false, 'plan.program.linked')
  const held = frame.projects.filter((project) => projects.includes(project.id))
  const iterations = iterationsOf(program.sprints)
  const waits = waitsOf(program, iterations)
  const words = text.trim().toLowerCase()
  const bound = new Set(program.blockers.flatMap(({ issue, by }) => [issue, by]))
  const issues = program.issues.filter((issue) => (!linked || bound.has(issue.id)) && `${issue.key} ${issue.summary} ${issue.assigneeName ?? ''}`.toLowerCase().includes(words))
  const late = [...waits.values()].filter((entries) => entries.some(isLate)).length
  const back = planAddress('program', asked, { issue: panel?.detail.issue.key ?? '' })
  const move = ({ card, column, lane }: Move) => {
    const issue = program.issues.find((entry) => String(entry.id) === card)
    const project = held.find((entry) => entry.id === issue?.projectId)
    const sprint = iterations.find((entry) => entry.id === column)?.sprints.find((entry) => entry.projectId === issue?.projectId)
    if (issue === undefined || project === undefined || sprint?.id === issue.sprintId) return
    const isOwn = lane === undefined || lane === String(issue.projectId)
    setRefused(!isOwn ? t('prj.program.otherProject') : sprint === undefined ? t('prj.program.noSprint', { name: project.name }) : '')
    if (isOwn && sprint !== undefined) void act('post', post(`/issues/${issue.id}/move`), { to: { sprintId: sprint.id }, back })
  }
  const open = (card: string) => {
    const issue = program.issues.find((entry) => String(entry.id) === card)
    if (issue) void visit('get', planAddress('program', asked, { issue: issue.key }))
  }
  const problem = error || refused
  const finding = useNarrowing(text, setText)
  return (
    <Shell frame={frame} title={t('prj.nav.plan')} active="plan" back={back} finding={finding} creating={creating} onCreating={setCreating}>
      <PlanHead active="program" asked={asked} plans={plans} projects={held} all={frame.projects} />
      <Stack gap={3}>
        <Row gap={2} wrap>
          <ToggleChip label={t('prj.program.linked')} pressed={linked} onChange={setLinked} />
          {late === 0 ? null : <Text tone="danger">{plural('prj.program.tooLate', late)}</Text>}
        </Row>
        {problem === '' ? null : <Callout tone="danger">{problem}</Callout>}
        {program.cut ? <Text tone="muted">{t('prj.plan.cut', { n: program.issues.length })}</Text> : null}
        {iterations.length === 0 ? (
          <Empty icon="board" title={t('prj.program.empty')} body={t('prj.program.emptyBody')} />
        ) : (
          <Board label={t('prj.program.title')} columns={columnsOf(iterations, t)} lanes={lanesOf(held)} cards={cardsOf({ issues, iterations, waits, types: config.types, t })} selected={panel ? String(panel.detail.issue.id) : undefined} onMove={held.some((project) => project.role >= ROLE.member) ? move : undefined} onOpen={open} />
        )}
      </Stack>
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={planAddress('program', asked)} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
