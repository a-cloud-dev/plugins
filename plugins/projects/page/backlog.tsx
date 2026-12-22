import { Button, List, ListItem, Row, Section, Text, useState, useVisit } from '@a-cloud/ui'
import { useAct } from './act.ts'
import type { IssueRequest } from './create-issue.tsx'
import { Cursor } from './cursor.tsx'
import { get, post } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { ROLE, usePlural, useText } from './model.ts'
import { Panel } from './panel.tsx'
import { leadingMarks, trailingMarks } from './rows.ts'
import { Shell } from './shell.tsx'
import { SprintDialog, type Asked } from './sprint-dialog.tsx'
import type { BacklogData, Config, Frame, IssueRow, PanelData, ProjectView, Sprint } from './types.ts'

type BacklogProps = { frame: Frame; project: ProjectView; config: Config; backlog: BacklogData; panel?: PanelData | null }

type SectionProps = {
  sprint: Sprint | null
  issues: IssueRow[]
  config: Config
  selected?: string
  canEdit: boolean
  blocked: boolean
  onOpen: (key: string) => void
  onAsk: (asked: Asked) => void
  onCreateSprint: () => void
  onCreateIssue: () => void
}

function Actions({ sprint, blocked, onAsk, onCreateSprint }: Pick<SectionProps, 'sprint' | 'blocked' | 'onAsk' | 'onCreateSprint'>) {
  const t = useText()
  if (sprint === null) return <Button variant="outlined" onPress={onCreateSprint}>{t('prj.sprint.create')}</Button>
  return sprint.state === 'active' ? (
    <Button variant="outlined" onPress={() => onAsk({ kind: 'complete', sprint })}>{t('prj.sprint.complete')}</Button>
  ) : (
    <Button variant="filled" disabled={blocked} onPress={() => onAsk({ kind: 'start', sprint })}>{t('prj.sprint.start')}</Button>
  )
}

function Stretch(props: SectionProps) {
  const t = useText()
  const plural = usePlural()
  const { sprint, issues, config, selected } = props
  const points = issues.reduce((sum, issue) => sum + (issue.points ?? 0), 0)
  const title = sprint?.name ?? t('prj.backlog.title')
  const state = sprint ? [t(`prj.sprint.${sprint.state}`)] : []
  return (
    <Section title={title} hint={[...state, plural('prj.backlog.issues', issues.length), t('prj.backlog.points', { points })].join(' · ')}>
      {props.canEdit ? (
        <Row gap={2} align="end">
          <Actions {...props} />
        </Row>
      ) : null}
      <List label={title} empty={t('prj.backlog.emptySection')}>
        {issues.map((issue) => (
          <ListItem key={issue.id} title={issue.summary} leading={leadingMarks(issue, config, t)} trailing={trailingMarks(issue, config, t)} struck={issue.resolved} selected={selected === issue.key} onPress={() => props.onOpen(issue.key)} />
        ))}
      </List>
      {props.canEdit ? <Button variant="text" onPress={props.onCreateIssue}>{t('prj.issue.create')}</Button> : null}
    </Section>
  )
}

export function ProjectBacklog({ frame, project, config, backlog, panel }: BacklogProps) {
  const t = useText()
  const visit = useVisit()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [asked, setAsked] = useState<Asked | null>(null)
  const base = `/${project.key}/backlog`
  const selected = panel?.detail.issue.key
  const back = selected ? `${base}?issue=${selected}` : base
  const sprints = backlog.sprints.filter((sprint) => sprint.state !== 'closed')
  const active = sprints.some((sprint) => sprint.state === 'active')
  const ofSprint = (id: number | null) => backlog.issues.filter((issue) => issue.sprintId === id)
  const open = (key: string) => void visit('get', get(`${base}?issue=${key}` as `/${string}/backlog`))
  const path = `/${project.key}/sprints` as const
  const shared = { config, selected, canEdit: project.role >= ROLE.member, blocked: active, onOpen: open, onAsk: setAsked }
  const createSprint = () => void act('post', post(path), { sprint: { op: 'create' }, back })
  const ordered = [...sprints.flatMap((sprint) => ofSprint(sprint.id)), ...ofSprint(null)]
  return (
    <Shell frame={frame} title={project.name} active="backlog" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="backlog" back={back} />
      {error ? <Text tone="danger">{error}</Text> : null}
      {sprints.map((sprint) => (
        <Stretch key={sprint.id} {...shared} sprint={sprint} issues={ofSprint(sprint.id)} onCreateSprint={createSprint} onCreateIssue={() => setCreating({ sprint: sprint.id })} />
      ))}
      <Stretch {...shared} sprint={null} issues={ofSprint(null)} onCreateSprint={createSprint} onCreateIssue={() => setCreating({ sprint: undefined })} />
      <Cursor keys={ordered.map((issue) => issue.key)} selected={selected} onOpen={open} />
      {asked ? (
        <SprintDialog
          key={`${asked.kind}${asked.sprint.id}`}
          asked={asked}
          others={sprints.filter((sprint) => sprint.id !== asked.sprint.id)}
          counts={{ done: ofSprint(asked.sprint.id).filter((issue) => issue.resolved).length, open: ofSprint(asked.sprint.id).filter((issue) => !issue.resolved).length }}
          path={path}
          back={back}
          onClose={() => setAsked(null)}
        />
      ) : null}
      {panel ? <Panel key={panel.detail.issue.id} data={panel} back={back} closed={base} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
