import { Button, List, Menu, Row, Section, Spacer, Text, useNarrow, type ComponentProps, type Mark } from '@a-cloud/ui'
import { atEnd, epicOf, filled, gap, inPlace, padded, pointsOf, type Columns } from './columns.ts'
import { Avatar, ListItem } from './fitting.tsx'
import { sharesOf } from './list-columns.ts'
import { assigneeMark, dayOf, stateMarks, parentMark, shortDate, statusSignal, typeMark, unusualPriority, usePlural, useText } from './model.ts'
import { sharesOfTypes, type Advice } from './sprint-advice.ts'
import type { Asked } from './sprint-dialog.tsx'
import type { Config, IssueRow, Sprint } from './types.ts'

const BACKLOG = 'backlog'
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

function useMarks({ issue, config, columns, selected }: LineProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const status = config.statuses.find((entry) => entry.id === issue.statusId)
  const type = typeMark(config.types.find((entry) => entry.id === issue.typeId))
  const person = assigneeMark(issue, t('prj.unassigned'))
  const signs = [...stateMarks(issue, t), ...unusualPriority(issue.priority, t)]
  const points: Mark = { kind: 'text', text: atEnd(pointsOf(issue, t), columns.points), tone: 'muted' }
  if (isNarrow) return { leading: [type], trailing: [...signs, points, person], description: [issue.key, status?.name].filter(Boolean).join(' · ') }
  const parent = parentMark(issue)
  const epic = parent?.kind === 'tag' ? padded({ ...parent, label: epicOf(issue) }, columns.epic) : gap(columns.epic)
  const leading: Mark[] = [type, { kind: 'text', text: filled(issue.key, columns.key), tone: 'muted' }]
  const about: Mark[] = [
    ...(selected === undefined ? epic : []),
    ...inPlace(signs, columns.signs),
    ...(status ? padded({ kind: 'chip', tinted: true, label: status.name, signal: statusSignal(status, config.statuses) }, columns.status) : []),
  ]
  const trailing = [...about.map((mark) => ({ ...mark, hideOnNarrow: true })), points, person]
  return { leading, trailing }
}

function IssueLine(props: LineProps) {
  const { issue, selected, onOpen } = props
  const marks = useMarks(props)
  return <ListItem id={String(issue.id)} title={issue.summary} struck={issue.resolved} selected={selected === issue.key} oneLine {...marks} onPress={() => onOpen(issue.key)} />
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

function Shares({ goal, issues }: { goal: string; issues: IssueRow[] }) {
  const t = useText()
  const nobody = t('prj.unassigned')
  const shares = sharesOf(issues, nobody)
  if (goal === '' && shares.length < 2) return null
  return (
    <Row gap={3} wrap>
      {goal === '' ? null : <Text tone="muted">{goal}</Text>}
      <Spacer />
      {shares.length < 2 ? null : (
        <Row gap={3} wrap>
          {shares.slice(0, MOST_SHARES).map(([name, sum]) => (
            <Row key={name} gap={1}>
              <Avatar {...(name === nobody ? {} : { name })} label={`${name}: ${sum}`} />
              <Text tone="muted">{String(sum)}</Text>
            </Row>
          ))}
        </Row>
      )}
    </Row>
  )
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
  const kinds = sprint?.state === 'planned' ? sharesOfTypes(issues, props.config.types) : ''
  const phone = useNarrow()
  const title = sprint?.name ?? t('prj.backlog.title')
  const here = new Set(issues.map((issue) => issue.id))
  const turn = sprint?.state === 'active' ? 'complete' : 'start'
  const actions = sprint === null
    ? [{ id: 'create', label: t('prj.sprint.create') }]
    : [{ id: 'edit', label: t('prj.edit') }, ...(canManage ? [{ id: turn, label: t(`prj.sprint.${turn}`), disabled: turn === 'start' && issues.length === 0 }] : [])]
  const act = (id: string) => (sprint === null ? props.onCreateSprint() : onAsk({ kind: id as Asked['kind'], sprint }))
  const check = (ids: string[]) => props.onCheck([...checked.filter((id) => !here.has(id)), ...ids.map(Number)])
  return (
    <Section title={title} {...(phone ? {} : { hint, ...(canEdit ? { actions, onAction: act } : {}) })}>
      {phone ? (
        <Row gap={2} align="between">
          <Text tone="muted">{hint}</Text>
          {canEdit ? <Menu label={t('prj.backlog.menu', { name: title })} icon="more" items={actions} onChoose={act} /> : null}
        </Row>
      ) : null}
      {sprint ? <Shares goal={sprint.goal} issues={phone ? [] : issues} /> : null}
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
