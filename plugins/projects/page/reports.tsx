import { Chart, Empty, ProgressBar, Row, Section, Select, Stack, StatusChip, Text, useState } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { issueAddress } from './address.ts'
import type { IssueRequest } from './create-issue.tsx'
import { Table } from './fitting.tsx'
import { get } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { IssueTable } from './issue-table.tsx'
import { filled } from './list-columns.ts'
import { dateOf, localDay, may, usePlural, useText } from './model.ts'
import { chartOf, stepsOf } from './report-charts.ts'
import { KINDS, lasting, rounded, SCRUM_KINDS, SPANNED, tableOf } from './report-lines.ts'
import { SprintAgain } from './sprint-again.tsx'
import { Shell } from './shell.tsx'
import type { Frame, Names, ProjectView, Report, Sprint } from './types.ts'

const SPANS = ['14', '30', '90', '180']

function Outcome({ report, names }: { report: Report; names: Names }) {
  const t = useText()
  const plural = usePlural()
  const { outcome } = report
  if (outcome === null) return null
  const added = new Set(outcome.added)
  const parts = [
    ['done', outcome.done],
    ['open', outcome.open],
    ['added', [...outcome.done, ...outcome.open].filter((issue) => added.has(issue.id))],
    ['removed', outcome.removed],
  ] as const
  return (
    <Stack gap={4}>
      {parts.filter(([, issues]) => issues.length > 0).map(([part, issues]) => (
        <Section key={part} title={`${t(`prj.report.outcome.${part}`)} (${issues.length})`} hint={plural('prj.backlog.points', issues.reduce((sum, issue) => sum + (issue.points ?? 0), 0))}>
          <IssueTable label={t(`prj.report.outcome.${part}`)} issues={issues} names={names} columns={['type', 'key', 'points', 'status', 'assignee']} />
        </Section>
      ))}
    </Stack>
  )
}

function Gathered({ gathered, names }: { gathered: NonNullable<Report['gathered']>; names: Names }) {
  const t = useText()
  const { totals, ready } = gathered
  const { issues: all, done, unestimated, recent } = totals
  if (all === 0) return <Empty icon="chart" title={t('prj.report.empty')} body={t('prj.report.emptyBody')} />
  const parts = [['open', gathered.open, all - done], ['done', gathered.done, done]] as const
  return (
    <Stack gap={4}>
      <Stack gap={1}>
        <ProgressBar label={t('prj.report.gathered', { done, all, points: rounded(totals.points), pointsDone: rounded(totals.pointsDone) })} value={done / all} />
        <Text>{t('prj.report.gathered', { done, all, points: rounded(totals.points), pointsDone: rounded(totals.pointsDone) })}</Text>
        {ready === null ? null : <Text>{t('prj.report.ready', { n: recent, date: dateOf(localDay(ready), t) })}</Text>}
        {unestimated > 0 ? <Text tone="muted">{t('prj.report.unestimated', { n: unestimated })}</Text> : null}
      </Stack>
      {gathered.steps && gathered.steps.length > 1 ? (
        <Section title={t('prj.report.steps')} hint={t(totals.points > 0 ? 'prj.report.stepsPoints' : 'prj.report.stepsIssues')}>
          <Chart {...stepsOf(gathered.steps, t)} />
        </Section>
      ) : null}
      {parts.filter(([, issues]) => issues.length > 0).map(([part, issues, count]) => (
        <Section key={part} title={`${t(`prj.report.outcome.${part}`)} (${count})`}>
          <IssueTable label={t(`prj.report.outcome.${part}`)} issues={issues} names={names} columns={filled(['type', 'key', 'points', 'status', 'assignee'], issues)} />
        </Section>
      ))}
    </Stack>
  )
}

function CycleSummary({ report }: { report: Report }) {
  const t = useText()
  const { cycle } = report
  if (cycle === null || cycle.count === 0) return null
  return <Text>{t('prj.report.cycleSummary', { n: cycle.count, average: lasting(cycle.average, t), median: lasting(cycle.median, t), most: lasting(cycle.most, t) })}</Text>
}

function emptyBody(kind: string, isWithoutSprint: boolean): string {
  if (isWithoutSprint) return 'prj.closing.unplanned'
  return { velocity: 'prj.closing.velocity', cycle: 'prj.report.cycle.empty', tracked: 'prj.report.tracked.empty' }[kind] ?? 'prj.report.emptyBody'
}

function SprintSummary({ report, lined }: { report: Report; lined: boolean }) {
  const t = useText()
  const sprint = report.sprint
  if (sprint === null) return null
  const burned = (report.burndown.findLast((point) => point.done !== null)?.done ?? 0) + report.sprintEarly.points
  const now = sprint.state === 'active' ? report.burndown.findLast((point) => point.remaining !== null) : undefined
  const behind = now && now.remaining !== null ? rounded(now.remaining - now.ideal) || null : null
  const points = { completed: rounded(sprint.completedPoints ?? burned), committed: rounded(sprint.committedPoints ?? 0) }
  return (
    <Row gap={2} wrap>
      <StatusChip label={t(`prj.sprint.${sprint.state}`)} signal={sprint.state === 'active' ? 'amber' : 'green'} />
      <Text>{t('prj.report.sprintSummary', { name: sprint.name, done: report.sprintDone, open: report.sprintOpen, ...points })}</Text>
      {behind === null ? null : <Text tone="muted">{t(behind > 0 ? 'prj.report.behind' : 'prj.report.ahead', { n: Math.abs(behind) })}</Text>}
      {lined && report.sprintEarly.issues > 0 ? <Text tone="muted">{t('prj.report.early', { n: report.sprintEarly.issues })}</Text> : null}
      {lined && sprint.startsAt === null && report.burndown.length > 0 ? <Text tone="muted">{t('prj.report.unstarted')}</Text> : null}
    </Row>
  )
}

type ProjectReportsProps = { frame: Frame; project: ProjectView; report: Report; names: Names; kind: string; sprints: Sprint[]; days: number }

export function ProjectReports({ frame, project, report, names, kind: asked, sprints, days }: ProjectReportsProps) {
  const t = useText()
  const visit = useTurn()
  const kinds = project.kind === 'scrum' ? [...SCRUM_KINDS, ...KINDS] : KINDS
  const kind = kinds.find((entry) => entry === asked) ?? kinds[0]!
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const base = `/${project.key}/reports`
  const { gathered } = report
  const chosen = String(gathered?.chosen ?? report.sprint?.id ?? '')
  const load = (wanted: { kind?: string; sprint?: string; days?: string }) => {
    const { sprint, ...rest } = { kind, sprint: chosen, days: String(days), ...wanted }
    void visit('get', get(`${base}?kind=${rest.kind}&days=${rest.days}${sprint === '' ? '' : `&sprint=${sprint}`}` as `/${string}/reports`))
  }
  const ofSprint = kind === 'burndown' || kind === 'burnup' || kind === 'sprint'
  const table = tableOf(kind, report, project.key, t)
  const chart = chartOf(kind, report, t)
  const spans = SPANS.includes(String(days)) ? SPANS : [...SPANS, String(days)]
  const isEmpty = kind === 'sprint' ? report.outcome === null : chart === null && table.rows.length === 0
  const isWithoutSprint = ofSprint && report.sprint === null
  const press = ({ at }: { at: number }) => {
    const issue = report.cycle?.issues.at(-1 - at)
    if (issue) void visit('get', issueAddress(project.key, issue.key))
  }
  const visitSprint = ({ at }: { at: number }) => {
    const bar = report.velocity[at]
    if (bar) load({ kind: 'sprint', sprint: String(bar.id) })
  }
  const presses: Record<string, { onPress: (part: { at: number }) => void }> = { cycle: { onPress: press }, velocity: { onPress: visitSprint } }
  return (
    <Shell frame={frame} title={project.name} active="reports" back={base} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="reports" back={base} />
      <Stack gap={3}>
        <Row gap={2} wrap>
          <Select compact label={t('prj.tab.reports')} value={kind} options={kinds.map((id) => ({ value: id, label: t(`prj.report.${id}`) }))} onChange={(next) => load({ kind: next, sprint: '' })} />
          {ofSprint && sprints.length > 0 ? <Select compact label={t('prj.field.sprint')} value={chosen} options={sprints.map((sprint) => ({ value: String(sprint.id), label: sprint.name }))} onChange={(next) => load({ sprint: next })} /> : null}
          {gathered && gathered.choices.length > 0 ? <Select compact search={gathered.choices.length > 12} label={t(`prj.report.${kind}`)} value={chosen} options={gathered.choices.map((choice) => ({ value: String(choice.id), label: choice.name }))} onChange={(next) => load({ sprint: next })} /> : null}
          {SPANNED.includes(kind) ? <Select compact label={t('prj.report.span')} value={String(days)} options={spans.map((span) => ({ value: span, label: t('prj.report.days', { n: span }) }))} onChange={(next) => load({ days: next })} /> : null}
          {ofSprint && report.sprint?.state === 'closed' && may(project, 'sprints') && !project.archived ? <SprintAgain key={report.sprint.id} projectKey={project.key} sprint={report.sprint} /> : null}
        </Row>
        <Text tone="muted">{t(`prj.report.${kind}.hint`)}</Text>
        {ofSprint ? <SprintSummary report={report} lined={kind !== 'sprint'} /> : null}
        {kind === 'cycle' ? <CycleSummary report={report} /> : null}
        {gathered ? <Gathered gathered={gathered} names={names} /> : isEmpty ? <Empty icon="chart" title={t(isWithoutSprint ? 'prj.board.noSprint' : 'prj.report.empty')} body={t(emptyBody(kind, isWithoutSprint))} /> : kind === 'sprint' ? <Outcome report={report} names={names} /> : (
          <>
            {chart ? <Chart {...chart} {...presses[kind]} /> : null}
            {table.rows.length > 0 ? <Table label={t(`prj.report.${kind}`)} {...table} /> : null}
          </>
        )}
      </Stack>
    </Shell>
  )
}
