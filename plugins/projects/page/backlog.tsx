import { Callout, Stack, useCall, useMemo, useRemember, useState } from '@a-cloud/ui'
import { BESIDE, useAct, useRefusal, useTurn } from './act.ts'
import { backlogAddress } from './address.ts'
import { EpicPanel } from './backlog-epics.tsx'
import { Filters, useFiltered } from './backlog-filters.tsx'
import { SprintStretch, targetOf, WaitingStretch } from './backlog-list.tsx'
import { columnsFor } from './columns.ts'
import { BulkBar } from './bulk-bar.tsx'
import { useChanging } from './changing.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { Cursor } from './cursor.tsx'
import { post } from './generated.ts'
import { useNarrowing } from './finding.ts'
import { ProjectHeader } from './header.tsx'
import { may, ROLE, usualType, useText } from './model.ts'
import { outcome, useBulk } from './moving.ts'
import { Panel } from './panel.tsx'
import { Shell } from './shell.tsx'
import { adviceFor } from './sprint-advice.ts'
import { SprintDialog, type Asked } from './sprint-dialog.tsx'
import { fullBacklog } from './lean.ts'
import type { Config, Frame, LeanBacklog, PanelData, Person, ProjectView } from './types.ts'

const MOST_CHECKED = 1000
const PORTION = 100
const MOST_SHOWN = 1500

type BacklogProps = { frame: Frame; project: ProjectView; config: Config; backlog: LeanBacklog; people: Person[]; panel?: PanelData | null }

export function ProjectBacklog({ frame, project, config, backlog: lean, people, panel }: BacklogProps) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const call = useCall()
  const refusal = useRefusal()
  const bulk = useBulk()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [asked, setAsked] = useState<Asked | null>(null)
  const [checked, setChecked] = useState<number[]>([])
  const [refused, setRefused] = useState('')
  const [unfolded, unfold] = useRemember<number[]>([], `sprints:${project.key}`)
  const [epicsShown, showEpics] = useRemember(false, 'backlog.epics')
  const backlog = useMemo(() => fullBacklog(lean, project.key), [lean, project.key])
  const { issues, filters } = useFiltered(backlog, project, frame.me)
  const selected = panel?.detail.issue.key
  const base = backlogAddress(project.key, backlog.asked)
  const back = backlogAddress(project.key, backlog.asked, selected)
  const sprints = backlog.sprints.filter((sprint) => sprint.state !== 'closed')
  const ofSprint = (id: number | null) => issues.filter((issue) => issue.sprintId === id)
  const open = (key: string) => void visit('get', backlogAddress(project.key, backlog.asked, key), undefined, BESIDE)
  const path = `/${project.key}/sprints` as const
  const canEdit = project.role >= ROLE.member && !project.archived
  const check = (ids: number[]) => setChecked(ids.slice(0, MOST_CHECKED))
  const shared = { config, selected, columns: columnsFor(issues, config.statuses, t), canEdit, canManage: canEdit && may(project, 'sprints'), onOpen: open, onAsk: setAsked, checked, onCheck: check }
  const next = sprints.find((sprint) => sprint.state === 'planned')
  const advice = next && canEdit && backlog.asked.version === 0 ? adviceFor(next, backlog.issues, backlog.usual) : null
  const createSprint = () => void act('post', post(path), { sprint: { op: 'create' }, back })
  const waiting = backlog.issues.filter((issue) => issue.sprintId === null).length
  const onMore = () => void visit('get', backlogAddress(project.key, { ...backlog.asked, shown: waiting + Math.max(PORTION, waiting) }, selected))
  const more = backlog.total > waiting ? { total: backlog.total, points: backlog.points, ...(backlog.issues.length < MOST_SHOWN ? { onMore } : {}) } : undefined
  const isFound = filters.text !== '' || filters.mine || filters.epic !== '' || filters.version !== 0
  const isOpen = (id: number) => unfolded.includes(id) || (isFound && ofSprint(id).length > 0)
  const turn = (id: number) => unfold(unfolded.includes(id) ? unfolded.filter((held) => held !== id) : [...unfolded, id])
  const shown = [...sprints.filter((sprint) => isOpen(sprint.id)).flatMap((sprint) => ofSprint(sprint.id)), ...ofSprint(null)]
  const ordered = [...sprints.flatMap((sprint) => ofSprint(sprint.id)), ...ofSprint(null)]
  const { changing, toast } = useChanging(config.statuses, () => {
    setChecked([])
    void visit('get', back)
  })
  const move = async (moved: Parameters<typeof targetOf>[1]) => {
    const to = targetOf(issues, moved)
    setRefused('')
    if (moved.items.length === 1) return void act('post', post(`/issues/${Number(moved.items[0])}/move`), { to, back })
    const result = await bulk(moved.items.map(Number), to)
    if (typeof result === 'string' || result.failed > 0) setRefused(typeof result === 'string' ? result : outcome(t, result))
    await visit('get', back)
  }
  const add = async (sprintId: number | undefined, summary: string) => {
    const { errors } = await call('post', post(`/${project.key}/issues`), { issue: { typeId: usualType(config.types)?.id, summary, sprintId } })
    const error = refusal(errors)
    setRefused(error === undefined ? '' : t('prj.refused.created', { error, summary }))
    await visit('get', back)
  }
  const counted = (id: number, isDone: boolean) => backlog.issues.filter((issue) => issue.sprintId === id && issue.resolved === isDone).length
  const finding = useNarrowing(filters.text, filters.onText)
  const resting = <Filters epics={backlog.epics} versions={config.versions.filter((version) => !version.archived)} epicsShown={epicsShown} onEpics={showEpics} {...filters} />
  return (
    <Shell frame={frame} title={project.name} active="backlog" back={back} current={project} finding={finding} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="backlog" back={back} />
      {canEdit ? <BulkBar canPlace ids={ordered.map((issue) => issue.id).filter((id) => checked.includes(id))} project={project} projects={frame.projects} config={{ ...config, sprints }} people={people} issues={backlog.issues} changing={changing} resting={resting} onNone={() => setChecked([])} /> : resting}
      {error || refused ? <Callout tone="danger">{error || refused}</Callout> : null}
      <Stack gap={4} aside>
        <Stack gap={4}>
          <Stack gap={2}>
            {sprints.map((sprint) => (
              <SprintStretch key={sprint.id} {...shared} sprint={sprint} advice={sprint.id === next?.id ? advice : null} issues={ofSprint(sprint.id)} isOpen={isOpen(sprint.id)} onTurn={() => turn(sprint.id)} onMove={(moved) => void move(moved)} onAdd={(summary) => void add(sprint.id, summary)} />
            ))}
          </Stack>
          <WaitingStretch {...shared} more={more} issues={ofSprint(null)} onCreateSprint={createSprint} onMove={(moved) => void move(moved)} onAdd={(summary) => void add(undefined, summary)} />
        </Stack>
        {epicsShown ? <EpicPanel epics={backlog.epics} chosen={filters.epic} canEdit={canEdit} onChoose={filters.onEpic} onCreate={() => setCreating({ childLevel: 0 })} /> : null}
      </Stack>
      {toast}
      <Cursor keys={shown.map((issue) => issue.key)} selected={selected} onOpen={open} />
      {asked ? (
        <SprintDialog
          key={`${asked.kind}${asked.sprint.id}`}
          asked={asked}
          running={sprints.filter((sprint) => sprint.state === 'active').map((sprint) => sprint.name)}
          others={sprints.filter((sprint) => sprint.id !== asked.sprint.id)}
          counts={{ done: counted(asked.sprint.id, true), open: counted(asked.sprint.id, false) }}
          path={path}
          back={back}
          onRemove={shared.canManage && asked.sprint.state === 'planned' ? () => setAsked({ kind: 'remove', sprint: asked.sprint }) : undefined}
          onClose={() => setAsked(null)}
        />
      ) : null}
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={base} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
