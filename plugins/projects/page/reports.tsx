import { Empty, List, ListItem, Row, Select, Spacer, Stack, StatusChip, Tabs, Text, useState, type Mark, type Signal } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import type { IssueRequest } from './create-issue.tsx'
import { get } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { dateOf, dayOf, useText } from './model.ts'
import { Shell } from './shell.tsx'
import type { Frame, ProjectView, Report, Sprint } from './types.ts'

type Kind = 'burndown' | 'velocity' | 'flow' | 'throughput'
type Part = { name: string; signal: Signal; value: number }
type Line = { id: string; title: string; parts: Part[] }

const SPANS = ['14', '30', '90', '180']
const MOST_LINES = 31

const rounded = (value: number): number => Math.round(value * 10) / 10

function thinned<T>(points: T[]): T[] {
  const every = Math.ceil(points.length / MOST_LINES)
  return points.filter((_, index) => (points.length - 1 - index) % every === 0)
}

function linesOf(kind: Kind, report: Report, t: (key: string) => string): Line[] {
  const day = (at: number) => ({ id: String(at), title: dateOf(dayOf(at), t) })
  if (kind === 'burndown') {
    return thinned(report.burndown).map((point) => ({ ...day(point.at), parts: [{ name: t('prj.report.remaining'), signal: 'indigo', value: point.remaining }, { name: t('prj.report.ideal'), signal: 'gray', value: point.ideal }] }))
  }
  if (kind === 'velocity') {
    return report.velocity.map((bar, index) => ({ id: String(index), title: bar.sprint, parts: [{ name: t('prj.report.committed'), signal: 'gray', value: bar.committed }, { name: t('prj.report.completed'), signal: 'green', value: bar.completed }] }))
  }
  if (kind === 'flow') {
    return thinned(report.flow).map((point) => ({ ...day(point.at), parts: [{ name: t('prj.cat.todo'), signal: 'gray', value: point.todo }, { name: t('prj.cat.progress'), signal: 'blue', value: point.progress }, { name: t('prj.cat.done'), signal: 'green', value: point.done }] }))
  }
  return report.throughput
    .filter((point) => point.created + point.resolved > 0)
    .slice(-MOST_LINES)
    .map((point) => ({ ...day(point.at), parts: [{ name: t('prj.report.created'), signal: 'red', value: point.created }, { name: t('prj.report.resolved'), signal: 'green', value: point.resolved }] }))
}

function Lines({ label, lines }: { label: string; lines: Line[] }) {
  const peak = Math.max(1, ...lines.flatMap((line) => line.parts.map((part) => part.value)))
  const marks = (line: Line): Mark[] =>
    line.parts.flatMap((part): Mark[] => [
      { kind: 'tag', label: `${part.name}: ${rounded(part.value)}`, signal: part.signal },
      { kind: 'progress', value: Math.min(1, Math.max(0, part.value / peak)), label: `${part.name}: ${rounded(part.value)}` },
    ])
  return (
    <List label={label}>
      {lines.map((line) => <ListItem key={line.id} title={line.title} trailing={marks(line)} />)}
    </List>
  )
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

type ProjectReportsProps = { frame: Frame; project: ProjectView; report: Report; sprints: Sprint[]; days: number }

export function ProjectReports({ frame, project, report, sprints, days }: ProjectReportsProps) {
  const t = useText()
  const visit = useTurn()
  const isScrum = project.kind === 'scrum'
  const kinds: Kind[] = isScrum ? ['burndown', 'velocity', 'flow', 'throughput'] : ['flow', 'throughput']
  const [kind, setKind] = useState<Kind>(kinds[0]!)
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const base = `/${project.key}/reports`
  const load = (sprint: string, span: string) => void visit('get', get(`${base}?days=${span}${sprint === '' ? '' : `&sprint=${sprint}`}` as `/${string}/reports`))
  const chosen = String(report.sprint?.id ?? '')
  const lines = linesOf(kind, report, t)
  const spans = SPANS.includes(String(days)) ? SPANS : [...SPANS, String(days)]
  return (
    <Shell frame={frame} title={project.name} active="reports" back={base} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="reports" back={base} />
      <Stack gap={3}>
        <Row gap={2} wrap>
          <Tabs label={t('prj.tab.reports')} active={kind} onChange={(id) => setKind(id as Kind)} items={kinds.map((id) => ({ id, label: t(`prj.report.${id}`) }))} />
          <Spacer />
          {kind === 'burndown' && sprints.length > 0 ? <Select compact label={t('prj.field.sprint')} value={chosen} options={sprints.map((sprint) => ({ value: String(sprint.id), label: sprint.name }))} onChange={(next) => load(next, String(days))} /> : null}
          {kind === 'flow' || kind === 'throughput' ? <Select compact label={t('prj.report.span')} value={String(days)} options={spans.map((span) => ({ value: span, label: t('prj.report.days', { n: span }) }))} onChange={(next) => load(chosen, next)} /> : null}
        </Row>
        {kind === 'burndown' ? <SprintSummary report={report} /> : null}
        {lines.length === 0 ? <Empty icon="chart" title={t('prj.report.empty')} body={t('prj.report.emptyBody')} /> : <Lines label={t(`prj.report.${kind}`)} lines={lines} />}
        <Text tone="muted" size="small">{t(`prj.report.${kind}.hint`)}</Text>
      </Stack>
    </Shell>
  )
}
