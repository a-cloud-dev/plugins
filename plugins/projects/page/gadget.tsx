import { IconButton, List, ListItem, Menu, Row, Section, Text } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { listAddress } from './address.ts'
import { IssueTable } from './issue-table.tsx'
import { filled } from './list-columns.ts'
import { dayOf, priorityOf, shortDate, useText } from './model.ts'
import type { GadgetData, Names } from './types.ts'

function useWord() {
  const t = useText()
  return (group: string | null, text: string) => (group === 'priority' ? t(priorityOf(Number(text)).key) : text || t('prj.unassigned'))
}

function Buckets({ data }: { data: GadgetData }) {
  const t = useText()
  const word = useWord()
  const peak = Math.max(1, ...data.buckets.map((bucket) => bucket.count))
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
  const parts = (counts: number[]) => counts.flatMap((count, index) => (count === 0 ? [] : [`${word(gadget.across, columns[index] ?? '')} ${count}`]))
  return (
    <List label={gadget.title} empty={t('prj.dashboard.none')}>
      {lines.map((line) => <ListItem key={line.label} title={word(gadget.groupBy, line.label)} description={parts(line.counts).join(' · ')} meta={String(line.total)} />)}
    </List>
  )
}

function Trend({ data }: { data: GadgetData }) {
  const t = useText()
  return (
    <List label={data.gadget.title}>
      {data.weeks.map(({ at, created, resolved }) => <ListItem key={at} title={t('prj.dashboard.week', { date: shortDate(dayOf(at), t) })} meta={t('prj.dashboard.flow', { created, resolved })} />)}
    </List>
  )
}

function Sprints({ data }: { data: GadgetData }) {
  const t = useText()
  const visit = useTurn()
  return (
    <List label={data.gadget.title} empty={t('prj.dashboard.noSprint')}>
      {data.sprints.map(({ id, name, project, endsAt, issues, done, points, pointsDone }) => {
        const [part, whole] = points > 0 ? [pointsDone, points] : [done, issues]
        const label = t(points > 0 ? 'prj.backlog.ofCapacity' : 'prj.release.progress', { points: part, capacity: whole, done: part, total: whole })
        return <ListItem key={id} title={name} description={project} meta={endsAt === null ? undefined : t('prj.release.due', { date: shortDate(dayOf(endsAt), t) })} trailing={[{ kind: 'text', text: label, tone: 'muted' }, { kind: 'progress', value: part / whole, label }]} onPress={() => void visit('get', listAddress('/search', { q: `sprint = "${name.replaceAll('"', '')}"` }))} />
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
    <Section title={`${gadget.title} (${total})`}>
      {error === null ? <Content data={data} names={names} /> : <Text tone="danger">{error}</Text>}
      <Row gap={1} align="end">
        <IconButton icon="open" label={`${t('prj.release.issues')}: ${gadget.title}`} onPress={() => void visit('get', listAddress('/search', { q: gadget.query }))} />
        {onAct ? <Menu label={`${t('prj.more')}: ${gadget.title}`} icon="more" items={items} onChoose={(id) => onAct(id as GadgetAction)} /> : null}
      </Row>
    </Section>
  )
}
