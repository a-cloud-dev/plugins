import { Button, List, ListItem, Menu, Row, SearchField, Section, Select, Spacer, Text, ToggleChip, useRemember, useState, type Mark } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import { quickly } from './board-model.ts'
import { BulkBar } from './bulk-bar.tsx'
import { BacklogBoard } from './backlog-board.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { Cursor } from './cursor.tsx'
import { get, post } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { dayOf, ROLE, shortDate, usePlural, useText } from './model.ts'
import { Panel } from './panel.tsx'
import { leadingMarks, trailingMarks } from './rows.ts'
import { Shell } from './shell.tsx'
import { SprintDialog, type Asked } from './sprint-dialog.tsx'
import type { BacklogData, Config, Frame, IssueRow, PanelData, Person, ProjectView, Sprint } from './types.ts'

const NO_EPIC = 'none'
const MOST_CHECKED = 200

type BacklogProps = { frame: Frame; project: ProjectView; config: Config; backlog: BacklogData; people: Person[]; panel?: PanelData | null }

type SectionProps = {
  sprint: Sprint | null
  issues: IssueRow[]
  config: Config
  selected?: string
  canEdit: boolean
  blocked: boolean
  canManage: boolean
  onOpen: (key: string) => void
  onAsk: (asked: Asked) => void
  onCreateSprint: () => void
  onCreateIssue: () => void
  checked: number[]
  onCheck: (id: number) => void
}

function Actions({ sprint, blocked, canManage, onAsk, onCreateSprint }: Pick<SectionProps, 'sprint' | 'blocked' | 'canManage' | 'onAsk' | 'onCreateSprint'>) {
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
        <Button variant="filled" disabled={blocked} onPress={() => onAsk({ kind: 'start', sprint })}>{t('prj.sprint.start')}</Button>
      )}
      <Menu label={`${t('prj.more')}: ${sprint.name}`} icon="more" items={items} onChoose={(id) => onAsk({ kind: id === 'remove' ? 'remove' : 'edit', sprint })} />
    </>
  )
}

function Stretch(props: SectionProps) {
  const t = useText()
  const plural = usePlural()
  const { sprint, issues, config, selected } = props
  const points = issues.reduce((sum, issue) => sum + (issue.points ?? 0), 0)
  const title = sprint?.name ?? t('prj.backlog.title')
  const dates = sprint?.startsAt && sprint.endsAt ? [`${shortDate(dayOf(sprint.startsAt), t)} – ${shortDate(dayOf(sprint.endsAt), t)}`] : []
  const state = sprint ? [t(`prj.sprint.${sprint.state}`), ...dates] : []
  return (
    <Section title={title} hint={[...state, plural('prj.backlog.issues', issues.length), t('prj.backlog.points', { points })].join(' · ')}>
      {props.canEdit ? (
        <Row gap={2} align="end">
          <Actions {...props} />
        </Row>
      ) : null}
      {sprint?.goal ? <Text tone="muted">{sprint.goal}</Text> : null}
      <List label={title} empty={t('prj.backlog.emptySection')}>
        {issues.map((issue) => {
          const isChecked = props.checked.includes(issue.id)
          const picked: Mark[] = isChecked ? [{ kind: 'icon', icon: 'check', label: t('prj.list.selected'), signal: 'blue' }] : []
          return (
            <ListItem
              key={issue.id}
              title={issue.summary}
              leading={[...picked, ...leadingMarks(issue, config, t)]}
              trailing={trailingMarks(issue, config, t)}
              struck={issue.resolved}
              selected={selected === issue.key}
              onPress={() => props.onOpen(issue.key)}
              actions={props.canEdit ? [{ id: 'check', icon: 'check', label: `${t('prj.list.select')}: ${issue.key}`, pressed: isChecked }] : undefined}
              onAction={() => props.onCheck(issue.id)}
            />
          )
        })}
      </List>
      {props.canEdit ? (
        <Row gap={2}>
          <Button variant="text" onPress={props.onCreateIssue}>{t('prj.issue.create')}</Button>
        </Row>
      ) : null}
    </Section>
  )
}

type FilterProps = { epics: IssueRow[]; layout: string; onLayout: (layout: string) => void; text: string; onText: (text: string) => void; mine: boolean; onMine: (mine: boolean) => void; epic: string; onEpic: (epic: string) => void }

function Filters({ epics, layout, onLayout, text, onText, mine, onMine, epic, onEpic }: FilterProps) {
  const t = useText()
  return (
    <Row gap={2} wrap>
      <SearchField label={t('prj.filter.text')} placeholder={t('prj.filter.text')} value={text} onChange={onText} />
      <ToggleChip label={t('prj.filter.mine')} pressed={mine} onChange={onMine} />
      <Spacer />
      <Select compact label={t('prj.field.epic')} value={epic} options={[{ value: '', label: t('prj.backlog.allEpics') }, { value: NO_EPIC, label: t('prj.group.noEpic') }, ...epics.slice(0, 490).map((entry) => ({ value: String(entry.id), label: entry.summary }))]} onChange={onEpic} />
      <Select compact label={t('prj.roadmap.layout')} value={layout} options={['list', 'plan'].map((id) => ({ value: id, label: t(`prj.backlog.${id}`) }))} onChange={onLayout} />
    </Row>
  )
}

function useFiltered(backlog: BacklogData, project: ProjectView, me: string) {
  const [text, onText] = useRemember('', `text:${project.key}`)
  const [mine, onMine] = useRemember(false, `mine:${project.key}`)
  const [epic, onEpic] = useRemember('', `epic:${project.key}`)
  const kept = quickly(backlog.issues, { text, mine, recent: false }, me)
  const issues = epic === '' ? kept : kept.filter((issue) => (epic === NO_EPIC ? issue.parentId === null : String(issue.parentId) === epic))
  return { issues, filters: { text, onText, mine, onMine, epic, onEpic } }
}

export function ProjectBacklog({ frame, project, config, backlog, people, panel }: BacklogProps) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [asked, setAsked] = useState<Asked | null>(null)
  const [checked, setChecked] = useState<number[]>([])
  const [layout, setLayout] = useRemember('list', 'backlog.layout')
  const { issues, filters } = useFiltered(backlog, project, frame.me)
  const base = `/${project.key}/backlog`
  const selected = panel?.detail.issue.key
  const back = selected ? `${base}?issue=${selected}` : base
  const sprints = backlog.sprints.filter((sprint) => sprint.state !== 'closed')
  const active = sprints.some((sprint) => sprint.state === 'active')
  const ofSprint = (id: number | null) => issues.filter((issue) => issue.sprintId === id)
  const open = (key: string) => void visit('get', get(`${base}?issue=${key}` as `/${string}/backlog`))
  const path = `/${project.key}/sprints` as const
  const canEdit = project.role >= ROLE.member && !project.archived
  const check = (id: number) => setChecked(checked.includes(id) ? checked.filter((entry) => entry !== id) : [...checked, id])
  const shared = { config, selected, canEdit, canManage: canEdit && project.role >= ROLE.admin, blocked: active, onOpen: open, onAsk: setAsked, checked, onCheck: check }
  const createSprint = () => void act('post', post(path), { sprint: { op: 'create' }, back })
  const ordered = [...sprints.flatMap((sprint) => ofSprint(sprint.id)), ...ofSprint(null)]
  const changed = () => {
    setChecked([])
    void visit('get', get(back as `/${string}/backlog`))
  }
  const counted = (id: number, isDone: boolean) => backlog.issues.filter((issue) => issue.sprintId === id && issue.resolved === isDone).length
  return (
    <Shell frame={frame} title={project.name} active="backlog" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="backlog" back={back} />
      <Filters epics={backlog.epics} layout={layout} onLayout={setLayout} {...filters} />
      {error ? <Text tone="danger">{error}</Text> : null}
      {checked.length > 0 ? <BulkBar ids={checked} project={project} config={{ ...config, sprints }} people={people} onDone={changed} onAll={() => setChecked(ordered.map((issue) => issue.id).slice(0, MOST_CHECKED))} onNone={() => setChecked([])} /> : null}
      {layout === 'plan' ? (
        <BacklogBoard issues={issues} sprints={sprints} config={config} selected={panel?.detail.issue.id} canEdit={canEdit} onOpen={open} onAdd={(sprint) => setCreating({ sprint })} onMove={(id, to) => void act('post', post(`/issues/${id}/move`), { to, back })} />
      ) : (
        [...sprints, null].map((sprint) => (
          <Stretch key={sprint?.id ?? 'backlog'} {...shared} sprint={sprint} issues={ofSprint(sprint?.id ?? null)} onCreateSprint={createSprint} onCreateIssue={() => setCreating({ sprint: sprint?.id })} />
        ))
      )}
      <Cursor keys={ordered.map((issue) => issue.key)} selected={selected} onOpen={open} />
      {asked ? (
        <SprintDialog
          key={`${asked.kind}${asked.sprint.id}`}
          asked={asked}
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
