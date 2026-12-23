import { Avatar, Button, List, ListItem, Row, Section, Spacer, Text, type ComponentProps, type Mark } from '@a-cloud/ui'
import { sharesOf } from './list-columns.ts'
import { assigneeMark, dayOf, stateMarks, parentMark, priorityMark, priorityOf, shortDate, statusSignal, typeMark, usePlural, useText } from './model.ts'
import type { Asked } from './sprint-dialog.tsx'
import type { Config, IssueRow, Sprint } from './types.ts'

export const BACKLOG = 'backlog'
const GROUP = 'issues'

type Moved = Parameters<NonNullable<ComponentProps<'List'>['onMove']>>[0]

type StretchProps = {
  sprint: Sprint | null
  issues: IssueRow[]
  config: Config
  selected?: string
  longest: number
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

const DIGIT_SPACE = '\u2007'

function IssueLine({ issue, config, selected, longest, onOpen }: Pick<StretchProps, 'config' | 'selected' | 'longest' | 'onOpen'> & { issue: IssueRow }) {
  const t = useText()
  const status = config.statuses.find((entry) => entry.id === issue.statusId)
  const parent = parentMark(issue)
  const trailing: Mark[] = [
    ...stateMarks(issue, t),
    ...(parent ? [parent] : []),
    ...(status ? [{ kind: 'chip', label: status.name, signal: statusSignal(status, config.statuses) } as const] : []),
    { kind: 'text', text: issue.points === null ? '–' : String(issue.points), tone: 'muted' },
    assigneeMark(issue, t('prj.unassigned')),
  ]
  return (
    <ListItem
      id={String(issue.id)}
      title={issue.summary}
      struck={issue.resolved}
      selected={selected === issue.key}
      leading={[typeMark(config.types.find((type) => type.id === issue.typeId)), priorityMark(issue.priority, t(priorityOf(issue.priority).key)), { kind: 'text', text: issue.key.padEnd(longest, DIGIT_SPACE), tone: 'muted' }]}
      trailing={trailing}
      onPress={() => onOpen(issue.key)}
    />
  )
}

function useHeadline({ sprint, issues, more }: Pick<StretchProps, 'sprint' | 'issues' | 'more'>) {
  const t = useText()
  const plural = usePlural()
  const points = more ? more.points : issues.reduce((sum, issue) => sum + (issue.points ?? 0), 0)
  const dates = sprint?.startsAt && sprint.endsAt ? [`${shortDate(dayOf(sprint.startsAt), t)} – ${shortDate(dayOf(sprint.endsAt), t)}`] : []
  const state = sprint ? [t(`prj.sprint.${sprint.state}`), ...dates] : []
  const sum = sprint?.capacity ? t('prj.backlog.ofCapacity', { points, capacity: sprint.capacity }) : t('prj.backlog.points', { points })
  const over = sprint?.capacity ? Math.round((points - sprint.capacity) * 10) / 10 : 0
  const extra = over > 0 ? [plural('prj.sprint.tooMuch', over)] : []
  return [...state, plural('prj.backlog.issues', more ? more.total : issues.length), sum, ...extra].join(' · ')
}

function Workload({ sprint, issues }: { sprint: Sprint; issues: IssueRow[] }) {
  const nobody = useText()('prj.unassigned')
  const shares = sharesOf(issues, nobody)
  if (shares.length < 2 && !sprint.goal) return null
  return (
    <Row gap={3} wrap>
      {sprint.goal ? <Text tone="muted">{sprint.goal}</Text> : null}
      <Spacer />
      {shares.length < 2 ? null : shares.map(([name, sum]) => (
        <Row key={name} gap={1}>
          <Avatar name={name === nobody ? undefined : name} label={name} />
          <Text size="small">{String(sum)}</Text>
        </Row>
      ))}
    </Row>
  )
}

export function Stretch(props: StretchProps) {
  const t = useText()
  const { sprint, issues, canEdit, canManage, checked, more, onAsk } = props
  const hint = useHeadline(props)
  const title = sprint?.name ?? t('prj.backlog.title')
  const here = new Set(issues.map((issue) => issue.id))
  const turn = sprint?.state === 'active' ? 'complete' : 'start'
  const actions = sprint === null
    ? [{ id: 'create', label: t('prj.sprint.create') }]
    : [{ id: 'edit', label: t('prj.edit') }, ...(canManage ? [{ id: turn, label: t(`prj.sprint.${turn}`), disabled: turn === 'start' && issues.length === 0 }] : [])]
  const act = (id: string) => (sprint === null ? props.onCreateSprint() : onAsk({ kind: id as Asked['kind'], sprint }))
  const check = (ids: string[]) => props.onCheck([...checked.filter((id) => !here.has(id)), ...ids.map(Number)])
  return (
    <Section title={title} hint={hint} {...(canEdit ? { actions, onAction: act } : {})}>
      {sprint ? <Workload sprint={sprint} issues={issues} /> : null}
      <List
        id={String(sprint?.id ?? BACKLOG)}
        group={GROUP}
        label={title}
        empty={t(sprint ? 'prj.backlog.emptySprint' : 'prj.backlog.emptySection')}
        {...(canEdit ? { selectable: true, selected: checked.filter((id) => here.has(id)).map(String), add: t('prj.issue.create'), onSelect: check, onMove: props.onMove, onAdd: props.onAdd } : {})}
      >
        {issues.map((issue) => <IssueLine key={issue.id} issue={issue} config={props.config} selected={props.selected} longest={props.longest} onOpen={props.onOpen} />)}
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
