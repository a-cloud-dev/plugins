import { Button, DateField, FileField, Row, Select, TextField, useState } from '@a-cloud/ui'
import { Labels } from './issue-labels.tsx'
import { securityOptions } from './issue-people.tsx'
import { assignable, PRIORITIES, priorityMark, typeMark, useText } from './model.ts'
import type { Needed } from './needed-fields.tsx'
import type { Epic } from './picks.ts'
import type { Config, IssueType, Person, ProjectView, SecurityLevel } from './types.ts'

export type More = { sprint: string | null; epic: string; labels: string[]; dueDate: string; points: string; files: string[] }

export const NO_MORE: More = { sprint: null, epic: '', labels: [], dueDate: '', points: '', files: [] }

const MANY = 12

type ChoicesProps = {
  projects: ProjectView[]
  project: string
  types: IssueType[]
  type: string
  people: Person[]
  me: string
  assignee: string
  levels: SecurityLevel[]
  security: string
  onProject: (key: string) => void
  onType: (type: string) => void
  onAssignee: (person: string) => void
  onSecurity: (level: string) => void
}

export function Choices({ projects, project, types, type, people, me, assignee, levels, security, onProject, onType, onAssignee, onSecurity }: ChoicesProps) {
  const t = useText()
  const nobody = { value: '', label: t('prj.unassigned') }
  return (
    <Row gap={2} wrap>
      <Select compact label={t('prj.field.project')} search={projects.length > MANY} value={project} options={projects.map((entry) => ({ value: entry.key, label: entry.name }))} onChange={onProject} />
      <Select compact label={t('prj.field.type')} value={type} options={types.map((entry) => ({ value: String(entry.id), label: entry.name, mark: typeMark(entry) }))} onChange={onType} />
      <Select compact label={t('prj.field.assignee')} search={people.length > MANY} value={assignee} options={[nobody, ...assignable(people, me).map(({ id, name }) => ({ value: id, label: name, mark: { kind: 'avatar', name } as const }))]} onChange={onAssignee} />
      {levels.length > 0 ? <Select compact label={t('prj.field.security')} value={security} options={securityOptions(levels, t)} onChange={onSecurity} /> : null}
    </Row>
  )
}

type CreateMoreProps = { priority: string; onPriority: (priority: string) => void; more: More; sprints: Config['sprints'] | null; sprint: string; epics: Epic[] | null; labels: string[] | null; needs: string[]; onChange: (more: More) => void; children: ReturnType<typeof Needed> }

export function CreateMore({ priority, onPriority, more, sprints, sprint, epics, labels, needs, onChange, children }: CreateMoreProps) {
  const t = useText()
  const [open, setOpen] = useState(false)
  const set = (changes: Partial<More>) => onChange({ ...more, ...changes })
  if (!open) return <Row gap={2}><Button variant="text" onPress={() => setOpen(true)}>{t('prj.issue.more')}</Button></Row>
  return (
    <>
      <Select label={t('prj.field.priority')} value={priority} options={PRIORITIES.map((entry) => ({ value: String(entry.value), label: t(entry.key), mark: priorityMark(entry.value, t(entry.key)) }))} onChange={onPriority} />
      {sprints ? <Select label={t('prj.field.sprint')} value={sprint} options={[{ value: '', label: t('prj.backlog.title') }, ...sprints.map((entry) => ({ value: String(entry.id), label: entry.name }))]} onChange={(next) => set({ sprint: next })} /> : null}
      {epics && epics.length > 0 ? <Select label={t('prj.field.epic')} search value={more.epic} options={[{ value: '', label: t('prj.group.noEpic') }, ...epics.map((epic) => ({ value: String(epic.id), label: `${epic.key} ${epic.summary}`.slice(0, 500) }))]} onChange={(epic) => set({ epic })} /> : null}
      {labels ? <Labels plain value={more.labels} known={labels} disabled={false} onChange={(next) => set({ labels: next })} /> : null}
      {needs.includes('dueDate') ? null : <DateField label={t('prj.field.dueDate')} value={more.dueDate} onChange={(dueDate) => set({ dueDate })} />}
      {needs.includes('points') ? null : <TextField label={t('prj.field.points')} maxLength={8} value={more.points} onChange={(points) => set({ points })} />}
      {children}
      <FileField label={t('prj.attachments')} multiple onChange={(picked) => set({ files: picked.map((file) => file.id) })} />
    </>
  )
}
