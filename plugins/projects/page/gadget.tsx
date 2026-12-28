import { Chart, List, Section, Stack, Text, type Signal } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { Changes } from './changes.tsx'
import { ListItem } from './fitting.tsx'
import { get } from './generated.ts'
import { listAddress } from './address.ts'
import { IssueTable } from './issue-table.tsx'
import { filled } from './list-columns.ts'
import { dateOf, dayOf, priorityOf, shortDate, useAmount, usePlural, useText } from './model.ts'
import { narrowed } from './narrowing.ts'
import { burndownOf } from './report-charts.ts'
import type { GadgetData, Names } from './types.ts'

const MOST_BARS = 8
const MOST_SERIES = 8

function useWord() {
  const t = useText()
  return (group: string | null, text: string) => (group === 'priority' ? t(priorityOf(Number(text)).key) : text || t(group === 'assignee' ? 'prj.unassigned' : 'prj.group.nothing'))
}

function useNarrowed({ query }: GadgetData['gadget']) {
  const visit = useTurn()
  return (...parts: [string | null, string | undefined][]) => void visit('get', listAddress('/search', { q: narrowed(query, parts) }))
}

function People({ data }: { data: GadgetData }) {
  const t = useText()
  const amount = useAmount()
  const { gadget, buckets } = data
  const open = useNarrowed(gadget)
  const named = buckets.filter(({ label }) => label !== '')
  const peak = Math.max(1, ...named.map(({ count }) => count))
  const nobody = buckets.filter(({ label }) => label === '')
  return (
    <List label={gadget.title} empty={t('prj.dashboard.none')}>
      {named.map(({ label, count }) => <ListItem key={label} title={label} leading={[{ kind: 'avatar', name: label }]} meta={amount(count)} trailing={[{ kind: 'progress', value: count / peak, label: amount(count) }]} onPress={() => open(['assignee', label])} />)}
      {nobody.map(({ count }) => <ListItem key="nobody" title={t('prj.unassigned')} leading={[{ kind: 'avatar', label: t('prj.unassigned') }]} meta={amount(count)} trailing={[]} onPress={() => open(['assignee', ''])} />)}
    </List>
  )
}

function Buckets({ data }: { data: GadgetData }) {
  const t = useText()
  const word = useWord()
  const { gadget, buckets } = data
  const open = useNarrowed(gadget)
  const names = buckets.map((bucket) => word(gadget.groupBy, bucket.label))
  const peak = Math.max(1, ...buckets.map((bucket) => bucket.count))
  const show = (at: number) => open([gadget.groupBy, buckets[at]?.label])
  if (names.length > 0 && names.length <= MOST_BARS) {
    const signals = gadget.groupBy === 'priority' ? { signals: buckets.map((bucket) => priorityOf(Number(bucket.label)).signal) } : {}
    const series = [{ id: 'issues', label: t('prj.report.col.issues'), signal: 'blue' as const, values: buckets.map((bucket) => bucket.count) }]
    return <Chart label={gadget.title} kind={gadget.kind === 'ring' ? 'ring' : 'bar'} x={{ kind: 'words', label: t(`prj.group.${gadget.groupBy}`), values: names, ...(gadget.kind === 'ring' ? signals : {}) }} series={series} onPress={({ at }) => show(at)} />
  }
  return (
    <List label={gadget.title} empty={t('prj.dashboard.none')}>
      {buckets.map((bucket, at) => (
        <ListItem key={bucket.label} title={word(gadget.groupBy, bucket.label)} meta={String(bucket.count)} trailing={[{ kind: 'progress', value: bucket.count / peak, label: String(bucket.count) }]} onPress={() => show(at)} />
      ))}
    </List>
  )
}

function Matrix({ data }: { data: GadgetData }) {
  const t = useText()
  const word = useWord()
  const { gadget, columns, lines } = data
  const open = useNarrowed(gadget)
  if (lines.length > 0 && lines.length <= MOST_BARS && columns.length <= MOST_SERIES) {
    const series = columns.map((column, at) => ({ id: column || 'none', label: word(gadget.across, column), values: lines.map((line) => line.counts[at] ?? 0) }))
    return <Chart label={gadget.title} kind="bar" stacked x={{ kind: 'words', label: t(`prj.group.${gadget.groupBy}`), values: lines.map((line) => word(gadget.groupBy, line.label)) }} series={series} onPress={({ series: id, at }) => open([gadget.groupBy, lines[at]?.label], [gadget.across, columns.find((column) => (column || 'none') === id)])} />
  }
  const parts = (counts: number[]) => counts.flatMap((count, index) => (count === 0 ? [] : [`${word(gadget.across, columns[index] ?? '')} ${count}`]))
  return (
    <List label={gadget.title} empty={t('prj.dashboard.none')}>
      {lines.map((line) => <ListItem key={line.label} title={word(gadget.groupBy, line.label)} description={parts(line.counts).join(' · ')} meta={String(line.total)} onPress={() => open([gadget.groupBy, line.label])} />)}
    </List>
  )
}

function Trend({ data }: { data: GadgetData }) {
  const t = useText()
  const { weeks } = data
  const line = (id: 'created' | 'resolved', signal: Signal) => ({ id, label: t(`prj.report.col.${id}`), signal, values: weeks.map((week) => week[id]) })
  return <Chart label={data.gadget.title} kind="bar" x={{ kind: 'days', label: t('prj.report.week'), values: weeks.map(({ at }) => dayOf(at)) }} series={[line('created', 'amber'), line('resolved', 'green')]} />
}

function Sprints({ data }: { data: GadgetData }) {
  const t = useText()
  const visit = useTurn()
  return (
    <List label={data.gadget.title} empty={t('prj.dashboard.noSprint')}>
      {data.sprints.map(({ id, name, project, endsAt, issues, done, points, pointsDone }) => {
        const [part, whole] = points > 0 ? [pointsDone, points] : [done, issues]
        const label = t(points > 0 ? 'prj.backlog.ofCapacity' : 'prj.release.progress', { points: part, capacity: whole, done: part, total: whole })
        return <ListItem key={id} title={name} description={[project, label, ...(endsAt === null ? [] : [t('prj.release.due', { date: shortDate(dayOf(endsAt), t) })])].join(' · ')} trailing={[{ kind: 'progress', value: part / whole, label }]} onPress={() => void visit('get', listAddress('/search', { q: `sprint = "${name.replaceAll('"', '')}"` }))} />
      })}
    </List>
  )
}

function Burndown({ data }: { data: GadgetData }) {
  const t = useText()
  const sprint = data.sprints[0]
  if (!sprint || data.burndown.length === 0) return <Text tone="muted">{t('prj.dashboard.noBurndown')}</Text>
  return (
    <Stack gap={2}>
      <Text tone="muted">{`${sprint.name} · ${sprint.project}`}</Text>
      <Chart {...burndownOf(data.burndown, t)} />
    </Stack>
  )
}

function Days({ data }: { data: GadgetData }) {
  const t = useText()
  const plural = usePlural()
  if (data.days.every(({ days }) => days === null)) return <Text tone="muted">{t('prj.dashboard.none')}</Text>
  const notes = data.days.map(({ issues }) => plural('prj.plan.issues', issues))
  const series = [{ id: 'days', label: t(`prj.dashboard.${data.gadget.kind}Days`), signal: 'violet' as const, values: data.days.map(({ days }) => days) }]
  return <Chart label={data.gadget.title} kind="bar" x={{ kind: 'days', label: t('prj.report.week'), values: data.days.map(({ at }) => dayOf(at)), notes }} series={series} />
}

function Stays({ data }: { data: GadgetData }) {
  const t = useText()
  const plural = usePlural()
  const { gadget, stays } = data
  const open = useNarrowed(gadget)
  if (stays.length === 0) return <Text tone="muted">{t('prj.dashboard.none')}</Text>
  const notes = stays.map(({ issues }) => plural('prj.plan.issues', issues))
  const series = [{ id: 'days', label: t('prj.report.averageDays'), signal: 'indigo' as const, values: stays.map(({ days }) => days) }]
  return <Chart label={gadget.title} kind="bar" x={{ kind: 'words', label: t('prj.group.status'), values: stays.map(({ status }) => status), notes }} series={series} onPress={({ at }) => open(['status', stays[at]?.status])} />
}

function Releases({ data }: { data: GadgetData }) {
  const t = useText()
  return (
    <List label={data.gadget.title} empty={t('prj.dashboard.noRelease')}>
      {data.ahead.map(({ id, name, project, projectKey, date, issues, done }) => {
        const progress = t('prj.release.progress', { done, total: issues })
        return <ListItem key={id} title={name} description={[project, progress, ...(date === null ? [] : [t('prj.release.due', { date: dateOf(date, t) })])].join(' · ')} trailing={[{ kind: 'progress', value: done / Math.max(1, issues), label: progress }]} to={get(`/${projectKey}/releases`)} />
      })}
    </List>
  )
}

function Note({ text }: { text: string }) {
  return (
    <Stack gap={1}>
      {text.split('\n').filter((line) => line.trim() !== '').map((line, at) => <Text key={at}>{line}</Text>)}
    </Stack>
  )
}

function Content({ data, names }: { data: GadgetData; names: Names }) {
  const t = useText()
  const { kind, title } = data.gadget
  if (kind === 'count' && data.gadget.groupBy === 'assignee') return <People data={data} />
  if (kind === 'count' || kind === 'ring') return <Buckets data={data} />
  if (kind === 'matrix') return <Matrix data={data} />
  if (kind === 'sprint') return <Sprints data={data} />
  if (kind === 'burndown') return <Burndown data={data} />
  if (kind === 'trend') return <Trend data={data} />
  if (kind === 'age' || kind === 'resolution') return <Days data={data} />
  if (kind === 'stays') return <Stays data={data} />
  if (kind === 'releases') return <Releases data={data} />
  if (kind === 'activity') return <Changes label={title} changes={data.changes} />
  if (kind === 'note') return <Note text={data.gadget.query} />
  return <IssueTable label={title} issues={data.issues} names={names} empty={t('prj.dashboard.none')} columns={filled(['key', 'status'], data.issues)} />
}

const COUNTED = ['list', 'count', 'ring', 'matrix', 'trend', 'age', 'resolution']

type GadgetProps = { data: GadgetData; names: Names; onEdit?: (() => void) | undefined }

export function Gadget({ data, names, onEdit }: GadgetProps) {
  const t = useText()
  const amount = useAmount()
  const visit = useTurn()
  const { gadget, total, error } = data
  const isCounted = COUNTED.includes(gadget.kind)
  const actions = onEdit ? [{ id: 'edit', label: t('prj.edit') }] : isCounted ? [{ id: 'open', label: t('prj.release.issues') }] : []
  const act = (id: string) => (id === 'edit' ? onEdit?.() : void visit('get', listAddress('/search', { q: gadget.query })))
  return (
    <Section title={isCounted ? `${gadget.title} (${amount(total)})` : gadget.title} actions={actions} onAction={act}>
      {error === null ? <Content data={data} names={names} /> : <Text tone="danger">{error}</Text>}
    </Section>
  )
}
