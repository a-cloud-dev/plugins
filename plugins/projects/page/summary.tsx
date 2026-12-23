import { Chart, List, ListItem, Section, Stack, Surface, useState, type Mark, type Signal } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { issueAddress, listAddress } from './address.ts'
import type { IssueRequest } from './create-issue.tsx'
import { ProjectHeader } from './header.tsx'
import { together, told } from './issue-comments.tsx'
import { dateTime, priorityMark, PRIORITIES, statusSignal, typeMark, usePlural, useText } from './model.ts'
import { isPhone } from './screen.ts'
import { Shell } from './shell.tsx'
import { fits, isNarrowed, narrowedQuery, NONE, SummaryFilter } from './summary-filter.tsx'
import type { Config, Frame, OverviewData, ProjectView } from './types.ts'

const MOST_PEOPLE = 10
const MOST_CHANGES = 8
const COUNTS = [
  { id: 'completed', sign: 'done', signal: 'green', q: 'resolved >= -7d' },
  { id: 'updated', sign: 'edit', signal: 'blue', q: 'updated >= -7d' },
  { id: 'created', sign: 'new', signal: 'violet', q: 'created >= -7d' },
  { id: 'due', sign: 'due', signal: 'orange', q: 'due >= 0d AND due <= 7d AND resolved is empty' },
] as const

type Line = { key: string; title: string; count: number; q: string; mark: Mark; signal?: Signal }

const quoted = (text: string) => `"${text.replaceAll('"', '\\"')}"`

function Shares({ title, hint, lines, onOpen }: { title: string; hint?: string; lines: Line[]; onOpen: (q: string) => void }) {
  const t = useText()
  const all = lines.reduce((sum, line) => sum + line.count, 0)
  const share = (count: number) => `${Math.round((count / Math.max(1, all)) * 100)} %`
  return (
    <Section title={title} {...(hint ? { hint } : {})}>
      <List label={title} empty={t('prj.summary.nothing')}>
        {lines.map((line) => <ListItem key={line.key} title={line.title} leading={[line.mark]} meta={`${line.count} · ${share(line.count)}`} trailing={[{ kind: 'progress', value: line.count / Math.max(1, all), label: share(line.count) }]} onPress={() => onOpen(line.q)} />)}
      </List>
    </Section>
  )
}

const MOST_BARS = 8

function Bars({ title, hint, lines, onOpen }: { title: string; hint?: string; lines: Line[]; onOpen: (q: string) => void }) {
  const t = useText()
  if (lines.length === 0 || lines.length > MOST_BARS) return <Shares title={title} hint={hint} lines={lines} onOpen={onOpen} />
  const series = [{ id: 'issues', label: t('prj.tab.issues'), signal: 'blue' as const, values: lines.map((line) => line.count) }]
  return (
    <Section title={title} {...(hint ? { hint } : {})}>
      <Chart label={title} kind="bar" x={{ kind: 'words', label: title, values: lines.map((line) => line.title) }} series={series} onPress={({ at }) => { if (lines[at]) onOpen(lines[at].q) }} />
    </Section>
  )
}

const HEIGHT = { phone: 420, wide: 210 }

type Counts = Record<(typeof COUNTS)[number]['id'], number>

function Overview({ counts, statuses, onOpen }: { counts: Counts; statuses: Line[]; onOpen: (q: string) => void }) {
  const t = useText()
  const [height, setHeight] = useState(isPhone() ? HEIGHT.phone : HEIGHT.wide)
  const all = statuses.reduce((sum, line) => sum + line.count, 0)
  const queries = new Map<string, string>([...COUNTS.map(({ id, q }) => [id, q] as const), ...statuses.map((line) => [line.key, line.q] as const)])
  const data = {
    numbers: COUNTS.map(({ id, sign, signal }) => ({ id, sign, signal, count: counts[id], words: t(`prj.summary.${id}`) })),
    title: t('prj.summary.statuses'),
    parts: statuses.map(({ key, title, signal = 'gray', count }) => ({ id: key, name: title, signal, count, share: `${Math.round((count / Math.max(1, all)) * 100)} %` })),
  }
  const heard = ({ type, data: value }: { type: string; data: unknown }) => {
    if (type === 'height' && typeof value === 'number') setHeight(Math.min(4000, Math.max(80, value)))
    const q = type === 'open' && typeof value === 'string' ? queries.get(value) : undefined
    if (q) onOpen(q)
  }
  return <Surface name="overview" label={t('prj.tab.summary')} height={height} data={data} onMessage={heard} />
}

function linesOf(cells: OverviewData['cells'], config: Config, t: ReturnType<typeof useText>) {
  const count = (fits: (cell: OverviewData['cells'][number]) => boolean) => cells.reduce((sum, cell) => (fits(cell) ? sum + cell.count : sum), 0)
  const done = new Set(config.statuses.filter((status) => status.category === 'done').map((status) => status.id))
  const open = cells.filter((cell) => !done.has(cell.status))
  const people = [...new Map(open.map((cell) => [cell.person, cell.name]))]
  const filled = (lines: Line[]) => lines.filter((line) => line.count > 0)
  return {
    statuses: filled(config.statuses.map((status) => ({ key: String(status.id), title: status.name, count: count((cell) => cell.status === status.id), q: `status = ${quoted(status.name)}`, mark: { kind: 'icon', icon: 'check', label: t(`prj.summary.${status.category}`), signal: statusSignal(status, config.statuses) }, signal: statusSignal(status, config.statuses) }))),
    priorities: filled(PRIORITIES.map(({ value, key, signal }) => ({ key, signal, title: t(key), count: open.reduce((sum, cell) => (cell.priority === value ? sum + cell.count : sum), 0), q: `priority = ${key.split('.').at(-1)} AND resolved is empty`, mark: priorityMark(value, t(key)) }))),
    types: filled(config.types.map((type) => ({ key: String(type.id), title: type.name, count: count((cell) => cell.kind === type.id), q: `type = ${quoted(type.name)}`, mark: typeMark(type) }))),
    people: filled(people.map(([person, name]): Line => ({ key: person, title: person === '' ? t('prj.unassigned') : (name ?? t('prj.deletedUser')), count: open.reduce((sum, cell) => (cell.person === person ? sum + cell.count : sum), 0), q: person === '' ? 'assignee is empty AND resolved is empty' : `assignee = ${quoted(name ?? person)} AND resolved is empty`, mark: { kind: 'avatar', ...(name ? { name } : {}), label: name ?? t('prj.unassigned') } }))).sort((a, b) => b.count - a.count).slice(0, MOST_PEOPLE),
  }
}

function Lately({ projectKey, changes }: { projectKey: string; changes: OverviewData['changes'] }) {
  const t = useText()
  const keys = [...new Set(changes.map(({ key }) => key))]
  const groups = keys.flatMap((key) => {
    const own = changes.filter((entry) => entry.key === key)
    return together(own.map(({ change }) => change)).map((group) => ({ key, summary: own[0]!.summary, group }))
  })
  const latest = groups.sort((a, b) => b.group[0]!.id - a.group[0]!.id).slice(0, MOST_CHANGES)
  return (
    <Section title={t('prj.summary.changes')}>
      <List label={t('prj.summary.changes')} empty={t('prj.summary.nothing')}>
        {latest.map(({ key, summary, group }) => {
          const { id, actorName, at } = group[0]!
          const name = actorName ?? t('prj.deletedUser')
          const lines = group.map((change) => told(change, t)).reverse()
          return <ListItem key={id} title={`${key} ${summary}`.slice(0, 500)} leading={[{ kind: 'avatar', name }]} description={`${name} ${lines.join(', ')}`.slice(0, 500)} meta={dateTime(at, t)} to={issueAddress(projectKey, key)} />
        })}
      </List>
    </Section>
  )
}

function Epics({ projectKey, epics }: { projectKey: string; epics: OverviewData['epics'] }) {
  const t = useText()
  const plural = usePlural()
  if (epics.length === 0) return null
  return (
    <Section title={t('prj.summary.epics')}>
      <List label={t('prj.summary.epics')}>
        {epics.map(({ id, key, summary, progress: { done, total } }) => <ListItem key={id} title={summary} meta={t('prj.release.progress', { done, total })} trailing={[{ kind: 'progress', value: done / Math.max(1, total), label: plural('prj.plan.issues', total) }]} to={issueAddress(projectKey, key)} />)}
      </List>
    </Section>
  )
}

function Components({ components, onOpen }: { components: OverviewData['components']; onOpen: (q: string) => void }) {
  const t = useText()
  if (components.length === 0) return null
  return (
    <Section title={t('prj.field.components')}>
      <List label={t('prj.field.components')}>
        {components.map(({ name, lead, open, total }) => <ListItem key={name} title={name} meta={t('prj.summary.open', { open, total })} trailing={lead === null ? [] : [{ kind: 'avatar', name: lead, label: `${t('prj.component.lead')}: ${lead}` }]} onPress={() => onOpen(`component = ${quoted(name)}`)} />)}
      </List>
    </Section>
  )
}

export function ProjectSummary({ frame, project, config, overview }: { frame: Frame; project: ProjectView; config: Config; overview: OverviewData }) {
  const t = useText()
  const visit = useTurn()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [chosen, setChosen] = useState(NONE)
  const back = `/${project.key}/summary` as const
  const cells = overview.cells.filter((cell) => fits(chosen, cell))
  const counts = Object.fromEntries(COUNTS.map(({ id }) => [id, cells.reduce((sum, cell) => sum + cell[id], 0)])) as Counts
  const list = (q: string) => void visit('get', listAddress(`/${project.key}/issues`, { q: narrowedQuery(q, chosen, overview.cells, config.types) }))
  const { statuses, priorities, types, people } = linesOf(cells, config, t)
  return (
    <Shell frame={frame} title={project.name} active="summary" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="summary" back={back} />
      <Stack gap={4}>
        <SummaryFilter cells={overview.cells} types={config.types} chosen={chosen} onChange={setChosen} />
        <Overview counts={counts} statuses={statuses} onOpen={list} />
        <Stack gap={4} columns={2}>
          <Stack gap={4}>
            <Shares title={t('prj.summary.people')} hint={t('prj.report.loads.hint')} lines={people} onOpen={list} />
            <Bars title={t('prj.summary.priorities')} hint={t('prj.summary.openOnly')} lines={priorities} onOpen={list} />
          </Stack>
          <Stack gap={4}>
            <Lately projectKey={project.key} changes={overview.changes.filter((change) => fits(chosen, change))} />
            {isNarrowed(chosen) ? null : <Epics projectKey={project.key} epics={overview.epics} />}
            {isNarrowed(chosen) ? null : <Components components={overview.components} onOpen={list} />}
            <Shares title={t('prj.summary.types')} lines={types} onOpen={list} />
          </Stack>
        </Stack>
      </Stack>
    </Shell>
  )
}
