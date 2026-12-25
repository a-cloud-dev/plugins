import { Callout, Empty, List, Section, Stack, Text, useNarrow, useState, type ComponentProps, type Mark, type Signal } from '@a-cloud/ui'
import { listAddress } from './address.ts'
import { daysLeft } from './board-sprint.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { ListItem, Table } from './fitting.tsx'
import { get } from './generated.ts'
import { dateOf, localDay, useText } from './model.ts'
import { planAddress, PlanHead } from './plan-head.tsx'
import { Shell } from './shell.tsx'
import type { Frame, ProjectStanding, ProjectView, Release, SavedPlan, SprintStanding, Standing } from './types.ts'

const BEHIND = 0.2
const MOST = 12
const NOTHING = { open: 0, resolved: 0, created: 0, overdue: 0, flagged: 0 }

type SummaryProps = { frame: Frame; projects: number[]; asked: string; plans: SavedPlan[]; standing: Standing; releases: Release[] }
type Row = ComponentProps<'Table'>['rows'][number]

export function sprintSignal({ startsAt, endsAt, total, done }: SprintStanding, now: number): Signal {
  if (total > 0 && done === total) return 'green'
  if (now > endsAt) return 'red'
  const elapsed = endsAt > startsAt ? (now - startsAt) / (endsAt - startsAt) : 0
  return total > 0 && done / total < elapsed - BEHIND ? 'amber' : 'blue'
}

const QUERIES = {
  open: 'resolved is empty',
  resolved: 'resolved >= -7d',
  created: 'created >= -7d',
  overdue: 'due < startOfDay() AND resolved is empty',
  flagged: 'flagged is not empty AND resolved is empty',
} as const

type Kind = keyof typeof QUERIES
const KINDS = Object.keys(QUERIES) as Kind[]

export function PlanSummary({ frame, projects, asked, plans, standing, releases }: SummaryProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const now = Date.now() / 1000
  const today = localDay(now)
  const chosen = frame.projects.filter((project) => projects.includes(project.id))
  const of = (id: number): Omit<ProjectStanding, 'projectId'> => standing.projects.find((entry) => entry.projectId === id) ?? NOTHING
  const sum = (kind: Kind) => standing.projects.reduce((all, entry) => all + entry[kind], 0)
  const number = (project: ProjectView, kind: Kind): Mark => {
    const count = of(project.id)[kind]
    if (count === 0) return { kind: 'text', text: '–', tone: 'muted' }
    const isBad = kind === 'overdue' || kind === 'flagged'
    return { kind: 'text', text: String(count), to: listAddress(`/${project.key}/issues`, { q: QUERIES[kind] }), ...(isBad ? { tone: 'danger' } : {}) }
  }
  const nameOf = (id: number) => chosen.find((project) => project.id === id)
  const ahead = releases.filter((release) => release.releaseDate !== null).sort((a, b) => (a.releaseDate ?? '').localeCompare(b.releaseDate ?? '')).slice(0, MOST)
  const row = (project: ProjectView): Row => ({ id: project.key, to: get(`/${project.key}/summary`), cells: [project.name, ...KINDS.map((kind) => number(project, kind))] })
  const words = (project: ProjectView) => KINDS.filter((kind) => of(project.id)[kind] > 0).map((kind) => `${t(`prj.standing.${kind}`)}: ${of(project.id)[kind]}`).join(' · ')
  const columns = [{ key: 'project', title: t('prj.field.project'), grow: true }, ...KINDS.map((kind) => ({ key: kind, title: t(`prj.standing.${kind}`), align: 'end' as const }))]
  const bar = (done: number, total: number): Mark[] => (total === 0 ? [] : [{ kind: 'progress', value: done / total, label: t('prj.release.progress', { done, total }) }])
  return (
    <Shell frame={frame} title={t('prj.nav.plan')} active="plan" back={planAddress('summary', asked)} creating={creating} onCreating={setCreating}>
      <PlanHead active="summary" asked={asked} plans={plans} projects={chosen} all={frame.projects} />
      {chosen.length === 0 ? <Empty icon="package" title={t('prj.standing.none')} /> : (
        <Stack gap={3}>
          {sum('resolved') + sum('created') === 0 ? <Text tone="muted">{t('prj.standing.quiet')}</Text> : <Callout tone={sum('created') > sum('resolved') ? 'warning' : 'success'}>{t('prj.standing.week', { resolved: sum('resolved'), created: sum('created') })}</Callout>}
          <Section title={t('prj.standing.title')} hint={t('prj.standing.hint')}>
            {isNarrow
              ? <List label={t('prj.standing.title')}>{chosen.map((project) => <ListItem key={project.id} title={project.name} description={words(project)} to={get(`/${project.key}/summary`)} />)}</List>
              : <Table label={t('prj.standing.title')} columns={columns} rows={chosen.map(row)} />}
          </Section>
          {standing.sprints.length === 0 ? null : (
            <Section title={t('prj.standing.sprints')} hint={t('prj.standing.sprintsHint')}>
              <List label={t('prj.standing.sprints')}>
                {standing.sprints.map((sprint) => {
                  const project = nameOf(sprint.projectId)
                  const about = [project?.name, t('prj.release.progress', { done: sprint.done, total: sprint.total })].filter(Boolean).join(' · ')
                  return <ListItem key={sprint.id} title={sprint.name} description={about} trailing={[...bar(sprint.done, sprint.total), { kind: 'chip', label: daysLeft(sprint, t), signal: sprintSignal(sprint, now) }]} to={get(`/${project?.key ?? ''}/board`)} />
                })}
              </List>
            </Section>
          )}
          {ahead.length === 0 ? null : (
            <Section title={t('prj.standing.releases')}>
              <List label={t('prj.standing.releases')}>
                {ahead.map((release) => {
                  const project = nameOf(release.projectId)
                  const isLate = (release.releaseDate ?? '') < today
                  const about = [project?.name, t('prj.release.progress', { done: release.done, total: release.total })].filter(Boolean).join(' · ')
                  return <ListItem key={release.id} title={release.name} description={about} trailing={[...bar(release.done, release.total), { kind: 'chip', label: dateOf(release.releaseDate ?? '', t), signal: isLate ? 'red' : 'gray' }]} to={get(`/${project?.key ?? ''}/releases/${release.id}`)} />
                })}
              </List>
            </Section>
          )}
        </Stack>
      )}
    </Shell>
  )
}
