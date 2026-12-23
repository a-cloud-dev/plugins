import { Chart, List, ListItem, Menu, Row, Section, Text, type Signal } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { listAddress } from './address.ts'
import { IssueTable } from './issue-table.tsx'
import { filled } from './list-columns.ts'
import { dayOf, priorityOf, shortDate, useText } from './model.ts'
import type { GadgetData, Names } from './types.ts'

const MOST_BARS = 8
const MOST_SERIES = 8

function useWord() {
  const t = useText()
  return (group: string | null, text: string) => (group === 'priority' ? t(priorityOf(Number(text)).key) : text || t('prj.unassigned'))
}

function Buckets({ data }: { data: GadgetData }) {
  const t = useText()
  const word = useWord()
  const names = data.buckets.map((bucket) => word(data.gadget.groupBy, bucket.label))
  const peak = Math.max(1, ...data.buckets.map((bucket) => bucket.count))
  if (names.length > 0 && names.length <= MOST_BARS) return <Chart label={data.gadget.title} kind="bar" x={{ kind: 'words', label: t(`prj.group.${data.gadget.groupBy}`), values: names }} series={[{ id: 'issues', label: t('prj.report.col.issues'), signal: 'blue', values: data.buckets.map((bucket) => bucket.count) }]} />
  return (
    <List label={data.gadget.title} empty={t('prj.dashboard.none')}>
      {data.buckets.map((bucket) => (
        <ListItem key={bucket.label} title={word(data.gadget.groupBy, bucket.label)} meta={String(bucket.count)} trailing={[{ kind: 'progress', value: bucket.count / peak, label: String(bucket.count) }]} />
      ))}
    </List>
  )
}

function Matrix({ data }: { data: GadgetData }) {
  const t = useText()
  const word = useWord()
  const { gadget, columns, lines } = data
  if (lines.length > 0 && lines.length <= MOST_BARS && columns.length <= MOST_SERIES) {
    const series = columns.map((column, at) => ({ id: column || 'none', label: word(gadget.across, column), values: lines.map((line) => line.counts[at] ?? 0) }))
    return <Chart label={gadget.title} kind="bar" stacked x={{ kind: 'words', label: t(`prj.group.${gadget.groupBy}`), values: lines.map((line) => word(gadget.groupBy, line.label)) }} series={series} />
  }
  const parts = (counts: number[]) => counts.flatMap((count, index) => (count === 0 ? [] : [`${word(gadget.across, columns[index] ?? '')} ${count}`]))
  return (
    <List label={gadget.title} empty={t('prj.dashboard.none')}>
      {lines.map((line) => <ListItem key={line.label} title={word(gadget.groupBy, line.label)} description={parts(line.counts).join(' · ')} meta={String(line.total)} />)}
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

function Content({ data, names }: { data: GadgetData; names: Names }) {
  const t = useText()
  const { kind, title } = data.gadget
  if (kind === 'count') return <Buckets data={data} />
  if (kind === 'matrix') return <Matrix data={data} />
  if (kind === 'sprint') return <Sprints data={data} />
  if (kind === 'trend') return <Trend data={data} />
  return <IssueTable label={title} issues={data.issues} names={names} empty={t('prj.dashboard.none')} columns={filled(['key', 'status'], data.issues)} />
}

export type GadgetAction = 'edit' | 'up' | 'down' | 'remove'

type GadgetProps = { data: GadgetData; names: Names; place: { first: boolean; last: boolean }; onAct?: ((action: GadgetAction) => void) | undefined }

export function Gadget({ data, names, place, onAct }: GadgetProps) {
  const t = useText()
  const visit = useTurn()
  const { gadget, total, error } = data
  const items = [
    { id: 'edit', label: t('prj.edit'), icon: 'edit' } as const,
    ...(place.first ? [] : [{ id: 'up', label: t('prj.dashboard.up') } as const]),
    ...(place.last ? [] : [{ id: 'down', label: t('prj.dashboard.down') } as const]),
    { id: 'remove', label: t('prj.dashboard.remove'), icon: 'trash', danger: true, separator: true } as const,
  ]
  return (
    <Section title={`${gadget.title} (${total})`} actions={[{ id: 'open', label: t('prj.release.issues') }]} onAction={() => void visit('get', listAddress('/search', { q: gadget.query }))}>
      {error === null ? <Content data={data} names={names} /> : <Text tone="danger">{error}</Text>}
      {onAct ? (
        <Row gap={1} align="end">
          <Menu label={`${t('prj.more')}: ${gadget.title}`} icon="more" items={items} onChoose={(id) => onAct(id as GadgetAction)} />
        </Row>
      ) : null}
    </Section>
  )
}
