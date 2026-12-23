import { Empty, Row, Section, Select, Stack, StatusChip, Table, Text, useState } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import type { IssueRequest } from './create-issue.tsx'
import { get } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { IssueTable } from './issue-table.tsx'
import { useText } from './model.ts'
import { KINDS, lasting, rounded, SCRUM_KINDS, SPANNED, tableOf } from './report-lines.ts'
import { Shell } from './shell.tsx'
import type { Frame, Names, ProjectView, Report, Sprint } from './types.ts'

const SPANS = ['14', '30', '90', '180']

function Outcome({ report, names }: { report: Report; names: Names }) {
  const t = useText()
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
        <Section key={part} title={`${t(`prj.report.outcome.${part}`)} (${issues.length})`} hint={t('prj.backlog.points', { points: rounded(issues.reduce((sum, issue) => sum + (issue.points ?? 0), 0)) })}>
          <IssueTable label={t(`prj.report.outcome.${part}`)} issues={issues} names={names} columns={['type', 'key', 'points', 'status', 'assignee']} />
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

function SprintSummary({ report }: { report: Report }) {
  const t = useText()
  const sprint = report.sprint
  if (sprint === null) return null
  const burned = (sprint.committedPoints ?? 0) - (report.burndown.at(-1)?.remaining ?? 0)
  const points = { completed: rounded(sprint.completedPoints ?? burned), committed: rounded(sprint.committedPoints ?? 0) }
  return (
    <Row gap={2}>
      <StatusChip label={t(`prj.sprint.${sprint.state}`)} signal={sprint.state === 'active' ? 'amber' : 'green'} />
      <Text>{t('prj.report.sprintSummary', { name: sprint.name, done: report.sprintDone, open: report.sprintOpen, ...points })}</Text>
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
  const chosen = String(report.sprint?.id ?? '')
  const load = (wanted: { kind?: string; sprint?: string; days?: string }) => {
    const { sprint, ...rest } = { kind, sprint: chosen, days: String(days), ...wanted }
    void visit('get', get(`${base}?kind=${rest.kind}&days=${rest.days}${sprint === '' ? '' : `&sprint=${sprint}`}` as `/${string}/reports`))
  }
  const ofSprint = kind === 'burndown' || kind === 'burnup' || kind === 'sprint'
  const table = tableOf(kind, report, project.key, t)
  const spans = SPANS.includes(String(days)) ? SPANS : [...SPANS, String(days)]
  const isEmpty = kind === 'sprint' ? report.outcome === null : table.rows.length === 0
  return (
    <Shell frame={frame} title={project.name} active="reports" back={base} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="reports" back={base} />
      <Stack gap={3}>
        <Row gap={2} wrap>
          <Select compact label={t('prj.tab.reports')} value={kind} options={kinds.map((id) => ({ value: id, label: t(`prj.report.${id}`) }))} onChange={(next) => load({ kind: next })} />
          {ofSprint && sprints.length > 0 ? <Select compact label={t('prj.field.sprint')} value={chosen} options={sprints.map((sprint) => ({ value: String(sprint.id), label: sprint.name }))} onChange={(next) => load({ sprint: next })} /> : null}
          {SPANNED.includes(kind) ? <Select compact label={t('prj.report.span')} value={String(days)} options={spans.map((span) => ({ value: span, label: t('prj.report.days', { n: span }) }))} onChange={(next) => load({ days: next })} /> : null}
        </Row>
        <Text tone="muted">{t(`prj.report.${kind}.hint`)}</Text>
        {ofSprint ? <SprintSummary report={report} /> : null}
        {kind === 'cycle' ? <CycleSummary report={report} /> : null}
        {isEmpty ? <Empty icon="chart" title={t('prj.report.empty')} body={t('prj.report.emptyBody')} /> : kind === 'sprint' ? <Outcome report={report} names={names} /> : <Table label={t(`prj.report.${kind}`)} {...table} />}
      </Stack>
    </Shell>
  )
}
