import { Button, List, ListItem, Row, Section, Text, type ComponentProps, type Mark } from '@a-cloud/ui'
import { atEnd, epicOf, filled, gap, padded, pointsOf, type Columns } from './columns.ts'
import { sharesOf } from './list-columns.ts'
import { assigneeMark, dayOf, stateMarks, parentMark, shortDate, statusSignal, typeMark, unusualPriority, usePlural, useText } from './model.ts'
import { sharesOfTypes, type Advice } from './sprint-advice.ts'
import { isPhone } from './screen.ts'
import type { Asked } from './sprint-dialog.tsx'
import type { Config, IssueRow, Sprint } from './types.ts'

export const BACKLOG = 'backlog'
const GROUP = 'issues'
const MOST_SHARES = 8

type Moved = Parameters<NonNullable<ComponentProps<'List'>['onMove']>>[0]

type StretchProps = {
  sprint: Sprint | null
  advice?: Advice | null
  issues: IssueRow[]
  config: Config
  selected?: string
  columns: Columns
  canEdit: boolean
  canManage: boolean
  checked: number[]
  onCheck: (ids: number[]) => void
  onOpen: (key: string) => void
  onAsk: (asked: Asked) => void
  onCreateSprint: () => void
  onMove: (moved: Moved) => void
  onAdd: (summary: string) => void
  more?: { total: number; points: number; onMore?: () => void }
}

export function targetOf(issues: IssueRow[], { items, list, before }: Moved): { sprintId: number | null; beforeId?: number; afterId?: number } {
  const sprintId = list === BACKLOG ? null : Number(list)
  if (before !== null) return { sprintId, beforeId: Number(before) }
  return { sprintId, afterId: issues.filter((issue) => issue.sprintId === sprintId && !items.includes(String(issue.id))).at(-1)?.id }
}

type LineProps = Pick<StretchProps, 'config' | 'selected' | 'columns' | 'onOpen'> & { issue: IssueRow }

function useMarks({ issue, config, columns }: LineProps) {
  const t = useText()
  const plural = usePlural()
  const status = config.statuses.find((entry) => entry.id === issue.statusId)
  const type = typeMark(config.types.find((entry) => entry.id === issue.typeId))
  const person = assigneeMark(issue, t('prj.unassigned'))
  if (isPhone()) {
    const facts = [issue.key, status?.name, issue.points === null ? '' : plural('prj.backlog.points', issue.points)]
    return { leading: [type], trailing: [...stateMarks(issue, t), ...unusualPriority(issue.priority, t), person], description: facts.filter(Boolean).join(' · ') }
  }
  const parent = parentMark(issue)
  const leading: Mark[] = [type, { kind: 'text', text: filled(issue.key, columns.key), tone: 'muted' }]
  const trailing: Mark[] = [
    ...stateMarks(issue, t),
    ...unusualPriority(issue.priority, t),
    ...(parent?.kind === 'tag' ? padded({ ...parent, label: epicOf(issue) }, columns.epic) : gap(columns.epic)),
    ...(status ? padded({ kind: 'chip', label: status.name, signal: statusSignal(status, config.statuses) }, columns.status) : []),
    { kind: 'text', text: atEnd(pointsOf(issue), columns.points), tone: 'muted' },
    person,
  ]
  return { leading, trailing }
}

function IssueLine(props: LineProps) {
  const { issue, selected, onOpen } = props
  const marks = useMarks(props)
  return <ListItem id={String(issue.id)} title={issue.summary} struck={issue.resolved} selected={selected === issue.key} {...marks} onPress={() => onOpen(issue.key)} />
}

function useHeadline({ sprint, issues, more }: Pick<StretchProps, 'sprint' | 'issues' | 'more'>) {
  const t = useText()
  const plural = usePlural()
  const points = more ? more.points : issues.reduce((sum, issue) => sum + (issue.points ?? 0), 0)
  const dates = sprint?.startsAt && sprint.endsAt ? [`${shortDate(dayOf(sprint.startsAt), t)} – ${shortDate(dayOf(sprint.endsAt), t)}`] : []
  const state = sprint ? [t(`prj.sprint.${sprint.state}`), ...dates] : []
  const sum = sprint?.capacity ? t('prj.backlog.ofCapacity', { points, capacity: sprint.capacity }) : plural('prj.backlog.points', points)
  const over = sprint?.capacity ? Math.round((points - sprint.capacity) * 10) / 10 : 0
  const extra = over > 0 ? [plural('prj.sprint.tooMuch', over)] : []
  return [...state, plural('prj.backlog.issues', more ? more.total : issues.length), sum, ...extra].join(' · ')
}

function sharedPoints(issues: IssueRow[], nobody: string): Mark[] {
  const shares = sharesOf(issues, nobody)
  if (shares.length < 2) return []
  return shares.slice(0, MOST_SHARES).flatMap(([name, sum]): Mark[] => [{ kind: 'avatar', ...(name === nobody ? {} : { name }), label: `${name}: ${sum}` }, { kind: 'text', text: String(sum), tone: 'muted' }])
}

function AdviceLine({ advice: { usual, points, verdict, by, unsized } }: { advice: Advice }) {
  const t = useText()
  const plural = usePlural()
  const told = t(`prj.advice.${verdict}`, { n: usual.sprints, low: usual.low, high: usual.high, points, by })
  return <Text tone={verdict === 'over' ? 'danger' : 'muted'}>{[told, unsized > 0 ? plural('prj.advice.unsized', unsized) : ''].filter(Boolean).join(' ')}</Text>
}

export function Stretch(props: StretchProps) {
  const t = useText()
  const { sprint, issues, canEdit, canManage, checked, more, onAsk } = props
  const hint = useHeadline(props)
  const facts = sprint && !isPhone() ? sharedPoints(issues, t('prj.unassigned')) : []
  const kinds = sprint?.state === 'planned' ? sharesOfTypes(issues, props.config.types) : ''
  const title = sprint?.name ?? t('prj.backlog.title')
  const here = new Set(issues.map((issue) => issue.id))
  const turn = sprint?.state === 'active' ? 'complete' : 'start'
  const actions = sprint === null
    ? [{ id: 'create', label: t('prj.sprint.create') }]
    : [{ id: 'edit', label: t('prj.edit') }, ...(canManage ? [{ id: turn, label: t(`prj.sprint.${turn}`), disabled: turn === 'start' && issues.length === 0 }] : [])]
  const act = (id: string) => (sprint === null ? props.onCreateSprint() : onAsk({ kind: id as Asked['kind'], sprint }))
  const check = (ids: string[]) => props.onCheck([...checked.filter((id) => !here.has(id)), ...ids.map(Number)])
  return (
    <Section title={title} hint={hint} {...(facts.length > 0 ? { facts } : {})} {...(canEdit ? { actions, onAction: act } : {})}>
      {sprint?.goal ? <Text tone="muted">{sprint.goal}</Text> : null}
      {kinds === '' ? null : <Text tone="muted">{t('prj.advice.types', { shares: kinds })}</Text>}
      {props.advice ? <AdviceLine advice={props.advice} /> : null}
      <List
        id={String(sprint?.id ?? BACKLOG)}
        group={GROUP}
        label={title}
        empty={t(sprint ? 'prj.backlog.emptySprint' : 'prj.backlog.emptySection')}
        {...(canEdit ? { selectable: true, selected: checked.filter((id) => here.has(id)).map(String), add: t('prj.issue.create'), onSelect: check, onMove: props.onMove, onAdd: props.onAdd } : {})}
      >
        {issues.map((issue) => <IssueLine key={issue.id} issue={issue} config={props.config} selected={props.selected} columns={props.columns} onOpen={props.onOpen} />)}
      </List>
      {more ? (
        <Row gap={2}>
          <Text tone="muted">{t('prj.backlog.shown', { shown: issues.length, total: more.total })}</Text>
          {more.onMore ? <Button variant="outlined" onPress={more.onMore}>{t('prj.backlog.more')}</Button> : <Text tone="muted">{t('prj.backlog.most')}</Text>}
        </Row>
      ) : null}
    </Section>
  )
}
