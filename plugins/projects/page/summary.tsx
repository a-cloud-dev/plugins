import { Chart, List, Section, Stack, Surface, Text, useNarrow, useState, type Mark, type Signal } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { About } from './about.tsx'
import { issueAddress, listAddress } from './address.ts'
import type { IssueRequest } from './create-issue.tsx'
import { ListItem } from './fitting.tsx'
import { get } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { Changes } from './changes.tsx'
import { priorityMark, PRIORITIES, ROLE, statusSignal, typeMark, useAmount, usePlural, useText } from './model.ts'
import { Shell } from './shell.tsx'
import { fits, isNarrowed, narrowedQuery, NONE, SummaryFilter } from './summary-filter.tsx'
import type { Colleague, Config, Frame, OverviewData, ProjectView, WebLink } from './types.ts'
import { WebLinkDialog, WebLinkRows } from './web-links.tsx'

const MOST_PEOPLE = 10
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
  const amount = useAmount()
  const all = lines.reduce((sum, line) => sum + line.count, 0)
  const share = (count: number) => `${Math.round((count / Math.max(1, all)) * 100)} %`
  return (
    <Section title={title} {...(hint ? { hint } : {})}>
      <List label={title} empty={t('prj.summary.nothing')}>
        {lines.map((line) => <ListItem key={line.key} title={line.title} leading={[line.mark]} meta={`${amount(line.count)} · ${share(line.count)}`} trailing={[{ kind: 'progress', value: line.count / Math.max(1, all), label: share(line.count) }]} onPress={() => onOpen(line.q)} />)}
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

const HEIGHT = { phone: 240, wide: 80 }

function Ring({ title, lines, onOpen }: { title: string; lines: Line[]; onOpen: (q: string) => void }) {
  const t = useText()
  if (lines.length === 0) return <Shares title={title} lines={lines} onOpen={onOpen} />
  const series = [{ id: 'issues', label: t('prj.tab.issues'), values: lines.map((line) => line.count) }]
  return (
    <Section title={title}>
      <Chart label={title} kind="ring" x={{ kind: 'words', label: t('prj.field.status'), values: lines.map((line) => line.title), signals: lines.map((line) => line.signal ?? 'gray') }} series={series} onPress={({ at }) => { if (lines[at]) onOpen(lines[at].q) }} />
    </Section>
  )
}

type Counts = Record<(typeof COUNTS)[number]['id'], number>

function Overview({ counts, onOpen }: { counts: Counts; onOpen: (q: string) => void }) {
  const t = useText()
  const amount = useAmount()
  const isNarrow = useNarrow()
  const [height, setHeight] = useState(isNarrow ? HEIGHT.phone : HEIGHT.wide)
  const queries = new Map<string, string>(COUNTS.map(({ id, q }) => [id, q]))
  const data = {
    numbers: COUNTS.map(({ id, sign, signal }) => ({ id, sign, signal, count: amount(counts[id]), words: t(`prj.summary.${id}`) })),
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
    people: filled(people.map(([person, name]): Line => ({ key: person, title: person === '' ? t('prj.unassigned') : (name ?? t('prj.deletedUser')), count: open.reduce((sum, cell) => (cell.person === person ? sum + cell.count : sum), 0), q: person === '' ? 'assignee is empty AND resolved is empty' : `assignee = ${quoted(name ?? person)} AND resolved is empty`, mark: { kind: 'avatar', ...(name ? { name } : {}), label: name ?? t('prj.unassigned') } }))).sort((a, b) => Number(a.key === '') - Number(b.key === '') || b.count - a.count).filter((line, at) => line.key === '' || at < MOST_PEOPLE),
  }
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

function Shortcuts({ project, shortcuts, back }: { project: ProjectView; shortcuts: WebLink[]; back: string }) {
  const t = useText()
  const [changing, setChanging] = useState(false)
  const isAdmin = project.role >= ROLE.admin && !project.archived
  if (shortcuts.length === 0 && !isAdmin) return null
  return (
    <Section title={t('prj.web.shortcuts')} {...(isAdmin ? { actions: [{ id: 'change', label: t(shortcuts.length === 0 ? 'prj.add' : 'prj.web.change') }], onAction: () => setChanging(true) } : {})}>
      {shortcuts.length === 0 ? <Text tone="muted">{t('prj.web.shortcutsHint')}</Text> : <WebLinkRows label={t('prj.web.shortcuts')} links={shortcuts} mayEdit={false} back={back} />}
      {changing ? <WebLinkDialog title={t('prj.web.shortcuts')} place={{ project: project.id }} links={shortcuts} back={back} onClose={() => setChanging(false)} /> : null}
    </Section>
  )
}

export function ProjectSummary({ frame, project, config, overview, shortcuts = [], crew = [], labels = [] }: { frame: Frame; project: ProjectView; config: Config; overview: OverviewData; shortcuts?: WebLink[]; crew?: Colleague[]; labels?: string[] }) {
  const t = useText()
  const visit = useTurn()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [chosen, setChosen] = useState(NONE)
  const narrowed = isNarrowed(chosen) || labels.length > 0
  const addressOf = (words: string[]) => (words.length === 0 ? `/${project.key}/summary` : `/${project.key}/summary?labels=${encodeURIComponent(words.join(' '))}`) as `/${string}/summary`
  const back = addressOf(labels)
  const cells = overview.cells.filter((cell) => fits(chosen, cell))
  const counts = Object.fromEntries(COUNTS.map(({ id }) => [id, cells.reduce((sum, cell) => sum + cell[id], 0)])) as Counts
  const list = (q: string) => void visit('get', listAddress(`/${project.key}/issues`, { q: narrowedQuery(q, chosen, labels, overview.cells, config.types) }))
  const { statuses, priorities, types, people } = linesOf(cells, config, t)
  const own = <Shortcuts project={project} shortcuts={shortcuts} back={back} />
  return (
    <Shell frame={frame} title={project.name} active="summary" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="summary" back={back} />
      <Stack gap={4}>
        <SummaryFilter cells={overview.cells} types={config.types} chosen={chosen} labels={{ all: overview.labels, chosen: labels }} onChange={setChosen} onLabels={(words) => void visit('get', get(addressOf(words)))} />
        <Overview counts={counts} onOpen={list} />
        <Stack gap={4} columns={2}>
          <Stack gap={4}>
            <Ring title={t('prj.summary.statuses')} lines={statuses} onOpen={list} />
            <Shares title={t('prj.summary.people')} hint={t('prj.report.loads.hint')} lines={people} onOpen={list} />
            <Bars title={t('prj.summary.priorities')} hint={t('prj.summary.openOnly')} lines={priorities} onOpen={list} />
          </Stack>
          <Stack gap={4}>
            {narrowed ? null : <About project={project} crew={crew} onOpen={list} />}
            {shortcuts.length > 0 ? own : null}
            <Section title={t('prj.summary.changes')}>
              <Changes label={t('prj.summary.changes')} changes={overview.changes.filter((change) => fits(chosen, change))} />
            </Section>
            {narrowed ? null : <Epics projectKey={project.key} epics={overview.epics} />}
            {narrowed ? null : <Components components={overview.components} onOpen={list} />}
            <Shares title={t('prj.summary.types')} lines={types} onOpen={list} />
            {shortcuts.length > 0 ? null : own}
          </Stack>
        </Stack>
      </Stack>
    </Shell>
  )
}
