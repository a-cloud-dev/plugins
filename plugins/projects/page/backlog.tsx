import { Button, Callout, Menu, Row, Section, Text, useRemember, useState, type ComponentProps } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import { backlogAddress } from './address.ts'
import { Filters, useFiltered } from './backlog-filters.tsx'
import { BulkBar } from './bulk-bar.tsx'
import { BacklogBoard } from './backlog-board.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { Cursor } from './cursor.tsx'
import { IssueTable } from './issue-table.tsx'
import { filled, PLANNING, sharesOf } from './list-columns.ts'
import { MoveTo } from './move-to.tsx'
import { QuickLine } from './quick-line.tsx'
import { post } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { dayOf, may, ROLE, shortDate, usePlural, useText } from './model.ts'
import { Panel } from './panel.tsx'
import { Shell } from './shell.tsx'
import { SprintDialog, type Asked } from './sprint-dialog.tsx'
import type { BacklogData, Config, Frame, IssueRow, PanelData, Person, ProjectView, Sprint } from './types.ts'

const MOST_CHECKED = 1000
const PORTION = 100

type BacklogProps = { frame: Frame; project: ProjectView; config: Config; backlog: BacklogData; people: Person[]; panel?: PanelData | null }

type SectionProps = {
  columns: readonly string[]
  sprint: Sprint | null
  issues: IssueRow[]
  config: Config
  canEdit: boolean
  canManage: boolean
  onOpen: (key: string) => void
  onAsk: (asked: Asked) => void
  onCreateSprint: () => void
  onCreateIssue: () => void
  quick: ComponentProps<'Row'>['children'] | null
  onMove: (issue: IssueRow) => void
  more?: { total: number; points: number; onMore: () => void }
  checked: number[]
  onCheck: (ids: number[]) => void
}

function Actions({ sprint, isEmpty, canManage, onAsk, onCreateSprint }: Pick<SectionProps, 'sprint' | 'canManage' | 'onAsk' | 'onCreateSprint'> & { isEmpty: boolean }) {
  const t = useText()
  if (sprint === null) return <Button variant="outlined" onPress={onCreateSprint}>{t('prj.sprint.create')}</Button>
  const items = [
    { id: 'edit', label: t('prj.sprint.edit'), icon: 'edit' } as const,
    ...(canManage && sprint.state === 'planned' ? [{ id: 'remove', label: t('prj.sprint.delete'), icon: 'trash', danger: true } as const] : []),
  ]
  return (
    <>
      {!canManage ? null : sprint.state === 'active' ? (
        <Button variant="outlined" onPress={() => onAsk({ kind: 'complete', sprint })}>{t('prj.sprint.complete')}</Button>
      ) : (
        <Button variant="filled" disabled={isEmpty} onPress={() => onAsk({ kind: 'start', sprint })}>{t('prj.sprint.start')}</Button>
      )}
      <Menu label={`${t('prj.more')}: ${sprint.name}`} icon="more" items={items} onChoose={(id) => onAsk({ kind: id === 'remove' ? 'remove' : 'edit', sprint })} />
    </>
  )
}

function Stretch(props: SectionProps) {
  const t = useText()
  const plural = usePlural()
  const { sprint, issues, config, columns } = props
  const { more } = props
  const points = more ? more.points : issues.reduce((sum, issue) => sum + (issue.points ?? 0), 0)
  const title = sprint?.name ?? t('prj.backlog.title')
  const dates = sprint?.startsAt && sprint.endsAt ? [`${shortDate(dayOf(sprint.startsAt), t)} – ${shortDate(dayOf(sprint.endsAt), t)}`] : []
  const state = sprint ? [t(`prj.sprint.${sprint.state}`), ...dates] : []
  const shares = sprint ? sharesOf(issues, t('prj.unassigned')) : []
  return (
    <Section title={title} hint={[...state, plural('prj.backlog.issues', more ? more.total : issues.length), sprint?.capacity ? t('prj.backlog.ofCapacity', { points, capacity: sprint.capacity }) : t('prj.backlog.points', { points })].join(' · ')}>
      {props.canEdit ? (
        <Row gap={2} align="end">
          <Actions {...props} isEmpty={!more && issues.length === 0} />
        </Row>
      ) : null}
      {sprint?.capacity && points > sprint.capacity ? <Callout tone="warning">{t('prj.sprint.tooMuch', { over: points - sprint.capacity })}</Callout> : null}
      {shares.length > 1 ? <Text tone="muted">{shares.map(([name, sum]) => `${name} ${sum}`).join(' · ')}</Text> : null}
      {sprint?.goal ? <Text tone="muted">{sprint.goal}</Text> : null}
      <IssueTable label={title} issues={issues} names={config} columns={columns} empty={t(sprint ? 'prj.backlog.emptySprint' : 'prj.backlog.emptySection')} onOpen={props.onOpen} {...(props.canEdit ? { checked: props.checked, onCheck: props.onCheck, onMove: props.onMove } : {})} />
      {more ? (
        <Row gap={2}>
          <Text tone="muted">{t('prj.backlog.shown', { shown: issues.length, total: more.total })}</Text>
          <Button variant="outlined" onPress={more.onMore}>{t('prj.backlog.more')}</Button>
        </Row>
      ) : null}
      {props.quick}
      {props.canEdit && !props.quick ? (
        <Row gap={2}>
          <Button variant="text" onPress={props.onCreateIssue}>{t('prj.issue.create')}</Button>
        </Row>
      ) : null}
    </Section>
  )
}

export function ProjectBacklog({ frame, project, config, backlog, people, panel }: BacklogProps) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [asked, setAsked] = useState<Asked | null>(null)
  const [checked, setChecked] = useState<number[]>([])
  const [writing, setWriting] = useState<number | null | undefined>(undefined)
  const [moving, setMoving] = useState<IssueRow | null>(null)
  const [layout, setLayout] = useRemember('list', 'backlog.layout')
  const { issues, filters } = useFiltered(backlog, project, frame.me)
  const selected = panel?.detail.issue.key
  const base = backlogAddress(project.key, backlog.asked)
  const back = backlogAddress(project.key, backlog.asked, selected)
  const sprints = backlog.sprints.filter((sprint) => sprint.state !== 'closed')
  const ofSprint = (id: number | null) => issues.filter((issue) => issue.sprintId === id)
  const open = (key: string) => void visit('get', backlogAddress(project.key, backlog.asked, key))
  const path = `/${project.key}/sprints` as const
  const canEdit = project.role >= ROLE.member && !project.archived
  const check = (ids: number[]) => setChecked(ids.slice(0, MOST_CHECKED))
  const shared = { config, columns: filled(PLANNING, issues), canEdit, canManage: canEdit && may(project, 'sprints'), onOpen: open, onAsk: setAsked, checked, onCheck: check }
  const createSprint = () => void act('post', post(path), { sprint: { op: 'create' }, back })
  const waiting = backlog.issues.filter((issue) => issue.sprintId === null).length
  const onMore = () => void visit('get', backlogAddress(project.key, { ...backlog.asked, shown: waiting + PORTION }, selected))
  const more = backlog.total > waiting ? { total: backlog.total, points: backlog.points, onMore } : undefined
  const ordered = [...sprints.flatMap((sprint) => ofSprint(sprint.id)), ...ofSprint(null)]
  const changed = () => {
    setChecked([])
    void visit('get', back)
  }
  const counted = (id: number, isDone: boolean) => backlog.issues.filter((issue) => issue.sprintId === id && issue.resolved === isDone).length
  return (
    <Shell frame={frame} title={project.name} active="backlog" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="backlog" back={back} />
      <Filters epics={backlog.epics} versions={config.versions.filter((version) => !version.archived)} layout={layout} onLayout={setLayout} {...filters} />
      {error ? <Callout tone="danger">{error}</Callout> : null}
      {checked.length > 0 ? <BulkBar canPlace ids={ordered.map((issue) => issue.id).filter((id) => checked.includes(id))} project={project} config={{ ...config, sprints }} people={people} onDone={changed} onNone={() => setChecked([])} /> : null}
      {layout === 'plan' ? (
        <BacklogBoard issues={issues} sprints={sprints} config={config} selected={panel?.detail.issue.id} canEdit={canEdit} onOpen={open} onAdd={(sprint) => setCreating({ sprint })} onMove={(id, to) => void act('post', post(`/issues/${id}/move`), { to, back })} />
      ) : (
        [...sprints, null].map((sprint) => (
          <Stretch key={sprint?.id ?? 'backlog'} {...shared} more={sprint === null ? more : undefined} sprint={sprint} issues={ofSprint(sprint?.id ?? null)} onCreateSprint={createSprint} onMove={setMoving} onCreateIssue={() => setWriting(sprint?.id ?? null)} quick={writing === (sprint?.id ?? null) ? <QuickLine project={project} config={config} where={sprint?.name ?? t('prj.backlog.title')} place={{ sprintId: sprint?.id }} back={back} onClose={() => setWriting(undefined)} /> : null} />
        ))
      )}
      <Cursor keys={ordered.map((issue) => issue.key)} selected={selected} onOpen={open} />
      {moving ? <MoveTo issue={moving} issues={issues} sprints={sprints} onMove={(to) => void act('post', post(`/issues/${moving.id}/move`), { to, back })} onClose={() => setMoving(null)} /> : null}
      {asked ? (
        <SprintDialog
          key={`${asked.kind}${asked.sprint.id}`}
          asked={asked}
          running={sprints.filter((sprint) => sprint.state === 'active').map((sprint) => sprint.name)}
          others={sprints.filter((sprint) => sprint.id !== asked.sprint.id)}
          counts={{ done: counted(asked.sprint.id, true), open: counted(asked.sprint.id, false) }}
          path={path}
          back={back}
          onClose={() => setAsked(null)}
        />
      ) : null}
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={base} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
