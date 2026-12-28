import { Button, List, Row, Section, Stack, Text, useNarrow, type ComponentProps, type Mark } from '@a-cloud/ui'
import { atEnd, epicOf, filled, gap, inPlace, padded, pointsOf, type Columns } from './columns.ts'
import { ListItem } from './fitting.tsx'
import { assigneeMark, stateMarks, parentMark, statusSignal, typeMark, unusualPriority, usePlural, useText } from './model.ts'
import type { Advice } from './sprint-advice.ts'
import type { Asked } from './sprint-dialog.tsx'
import { GROUP, SprintFacts, SprintLine } from './sprint-line.tsx'
import type { Config, IssueRow, Sprint } from './types.ts'

const BACKLOG = 'backlog'

type Moved = Parameters<NonNullable<ComponentProps<'List'>['onMove']>>[0]

type StretchProps = {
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
  onMove: (moved: Moved) => void
  onAdd: (summary: string) => void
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

type RowsProps = StretchProps & { id: string; label: string; empty: string }

function Rows({ id, label, empty, issues, canEdit, checked, ...props }: RowsProps) {
  const t = useText()
  const here = new Set(issues.map((issue) => issue.id))
  const check = (ids: string[]) => props.onCheck([...checked.filter((held) => !here.has(held)), ...ids.map(Number)])
  return (
    <List
      id={id}
      group={GROUP}
      label={label}
      empty={empty}
      {...(canEdit ? { selectable: true, selected: checked.filter((held) => here.has(held)).map(String), add: t('prj.issue.create'), onSelect: check, onMove: props.onMove, onAdd: props.onAdd } : {})}
    >
      {issues.map((issue) => <IssueLine key={issue.id} issue={issue} config={props.config} selected={props.selected} columns={props.columns} onOpen={props.onOpen} />)}
    </List>
  )
}

export function SprintStretch({ sprint, advice, isOpen, onTurn, ...props }: StretchProps & { sprint: Sprint; advice: Advice | null; isOpen: boolean; onTurn: () => void }) {
  const t = useText()
  const { issues, canManage, onAsk } = props
  return (
    <Stack gap={2}>
      <SprintLine sprint={sprint} issues={issues} canEdit={props.canEdit} canManage={canManage} isOpen={isOpen} onAsk={onAsk} onTurn={onTurn} onMove={props.onMove} />
      {isOpen ? <SprintFacts sprint={sprint} issues={issues} config={props.config} advice={advice} canManage={canManage} onAsk={onAsk} /> : null}
      {isOpen ? <Rows {...props} id={String(sprint.id)} label={sprint.name} empty={t('prj.backlog.emptySprint')} /> : null}
    </Stack>
  )
}

type WaitingProps = StretchProps & { onCreateSprint: () => void; more?: { total: number; points: number; onMore?: () => void } | undefined }

export function WaitingStretch({ more, onCreateSprint, ...props }: WaitingProps) {
  const t = useText()
  const plural = usePlural()
  const { issues, canEdit } = props
  const points = more ? more.points : issues.reduce((sum, issue) => sum + (issue.points ?? 0), 0)
  const hint = [plural('prj.backlog.issues', more ? more.total : issues.length), plural('prj.backlog.points', points)].join(' · ')
  const title = t('prj.backlog.title')
  return (
    <Section title={title} hint={hint} {...(canEdit ? { actions: [{ id: 'create', label: t('prj.sprint.create') }], onAction: onCreateSprint } : {})}>
      <Rows {...props} id={BACKLOG} label={title} empty={t('prj.backlog.emptySection')} />
      {more ? (
        <Row gap={2}>
          <Text tone="muted">{t('prj.backlog.shown', { shown: issues.length, total: more.total })}</Text>
          {more.onMore ? <Button variant="outlined" onPress={more.onMore}>{t('prj.backlog.more')}</Button> : <Text tone="muted">{t('prj.backlog.most')}</Text>}
        </Row>
      ) : null}
    </Section>
  )
}
