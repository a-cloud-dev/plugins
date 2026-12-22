import { Avatar, DateField, MultiSelectField, Properties, Property, Select, Stack, Text, TextField } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { patch, post } from './generated.ts'
import { minutesText, parseMinutes, PRIORITIES, priorityMark, statusSignal, useText } from './model.ts'
import type { IssueProps } from './issue.tsx'
import type { Config } from './types.ts'

type Change = (changes: Record<string, unknown>) => void

type Rows = { data: IssueProps['data']; change: Change }

function Line({ label, value, disabled, onCommit }: { label: string; value: string; disabled: boolean; onCommit: (text: string) => void }) {
  return (
    <Property label={label}>
      <TextField label={label} value={value} placeholder="—" disabled={disabled} onCommit={onCommit} />
    </Property>
  )
}

function Planning({ data, change }: Rows) {
  const t = useText()
  const { detail } = data
  const issue = detail.issue
  const disabled = !detail.mayEdit
  const date = (field: 'startDate' | 'dueDate', label: string) => (
    <Property label={label}>
      <DateField label={label} value={issue[field] ?? ''} disabled={disabled} onChange={(value) => change({ [field]: value === '' ? null : value })} />
    </Property>
  )
  const estimate = (field: 'originalEstimate' | 'remainingEstimate', label: string) => (
    <Line label={label} value={minutesText(detail[field])} disabled={disabled} onCommit={(text) => { const minutes = parseMinutes(text); if (minutes !== undefined) change({ [field]: minutes }) }} />
  )
  return (
    <>
      {date('startDate', t('prj.field.startDate'))}
      {date('dueDate', t('prj.field.dueDate'))}
      {estimate('originalEstimate', t('prj.field.estimate'))}
      {estimate('remainingEstimate', t('prj.field.remaining'))}
    </>
  )
}

function Catalogue({ data, change }: Rows) {
  const t = useText()
  const { detail, config } = data
  const group = (field: 'componentIds' | 'versionIds', label: string, entries: { id: number; name: string }[]) =>
    entries.length === 0 ? null : (
      <Property label={label}>
        <MultiSelectField label={label} disabled={!detail.mayEdit} values={detail[field].map(String)} options={entries.map((entry) => ({ value: String(entry.id), label: entry.name }))} onChange={(values) => change({ [field]: values.map(Number) })} />
      </Property>
    )
  return (
    <>
      {group('componentIds', t('prj.field.components'), config.components)}
      {group('versionIds', t('prj.field.versions'), config.versions.filter((version) => !version.archived || detail.versionIds.includes(version.id)))}
      {config.fields.map((field) => <Custom key={field.id} field={field} data={data} change={change} />)}
    </>
  )
}

function Custom({ field, data, change }: Rows & { field: Config['fields'][number] }) {
  const current = data.detail.values[String(field.id)]
  const value = current === undefined || current === null ? '' : String(current)
  const set = (next: string | number | null) => change({ values: { [field.id]: next } })
  const disabled = !data.detail.mayEdit
  if (field.kind === 'select') {
    return (
      <Property label={field.name}>
        <Select label={field.name} disabled={disabled} value={value} options={[{ value: '', label: '—' }, ...field.options.map((option) => ({ value: option, label: option }))]} onChange={(next) => set(next === '' ? null : next)} />
      </Property>
    )
  }
  if (field.kind === 'date') {
    return (
      <Property label={field.name}>
        <DateField label={field.name} disabled={disabled} value={value} onChange={(next) => set(next === '' ? null : next)} />
      </Property>
    )
  }
  return <Line label={field.name} disabled={disabled} value={value} onCommit={(text) => set(text.trim() === '' ? null : field.kind === 'number' ? Number(text.replace(',', '.')) : text)} />
}

function SprintRow({ data, back, act }: { data: IssueProps['data']; back: string; act: ReturnType<typeof useAct>['act'] }) {
  const t = useText()
  const { detail, config } = data
  const issue = detail.issue
  const level = config.types.find((type) => type.id === issue.typeId)?.level
  if (data.project.kind !== 'scrum' || level !== 1) return null
  return (
    <Property label={t('prj.field.sprint')}>
      <Select
        label={t('prj.field.sprint')}
        disabled={!detail.mayEdit}
        value={issue.sprintId === null ? '' : String(issue.sprintId)}
        options={[{ value: '', label: t('prj.backlog.title') }, ...config.sprints.map((sprint) => ({ value: String(sprint.id), label: sprint.name }))]}
        onChange={(value) => void act('post', post(`/issues/${issue.id}/move`), { to: { sprintId: value === '' ? null : Number(value) }, back })}
      />
    </Property>
  )
}

function Choices({ data, back, change, act }: Rows & { back: string; act: ReturnType<typeof useAct>['act'] }) {
  const t = useText()
  const { detail, config, people } = data
  const issue = detail.issue
  const disabled = !detail.mayEdit
  const allowed = [issue.statusId, ...detail.transitions.map((transition) => transition.toStatusId)]
  const statuses = config.statuses.filter((status) => allowed.includes(status.id)).map((status) => ({ value: String(status.id), label: status.name, signal: statusSignal(status, config.statuses) }))
  const face = (name: string) => ({ kind: 'avatar', name }) as const
  const assignee = issue.assigneeId ?? ''
  const known = people.map((person) => ({ value: person.id, label: person.name, mark: face(person.name) }))
  const gone = issue.assigneeName ?? t('prj.deletedUser')
  const current = assignee === '' || known.some((entry) => entry.value === assignee) ? [] : [{ value: assignee, label: gone, mark: face(gone) }]
  const unassigned = { value: '', label: t('prj.unassigned'), mark: { kind: 'avatar', label: t('prj.unassigned') } as const }
  const priorities = PRIORITIES.map((entry) => ({ value: String(entry.value), label: t(entry.key), mark: priorityMark(entry.value, t(entry.key)) }))
  return (
    <>
      <Property label={t('prj.field.status')}>
        <Select label={t('prj.field.status')} disabled={disabled} value={String(issue.statusId)} options={statuses} onChange={(value) => void act('post', post(`/issues/${issue.id}/move`), { to: { statusId: Number(value) }, back })} />
      </Property>
      <Property label={t('prj.field.assignee')}>
        <Select label={t('prj.field.assignee')} search disabled={disabled} value={assignee} options={[unassigned, ...known, ...current]} onChange={(value) => change({ assigneeId: value === '' ? null : value })} />
      </Property>
      <Property label={t('prj.field.priority')}>
        <Select label={t('prj.field.priority')} disabled={disabled} value={String(issue.priority)} options={priorities} onChange={(value) => change({ priority: Number(value) })} />
      </Property>
    </>
  )
}

export function Fields({ data, back }: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const { detail } = data
  const issue = detail.issue
  const disabled = !detail.mayEdit
  const change: Change = (changes) => void act('patch', patch(`/issues/${issue.id}`), { patch: changes, back })
  return (
    <Stack gap={2}>
      {error ? <Text tone="danger">{error}</Text> : null}
      <Properties label={issue.key}>
        <Choices data={data} back={back} change={change} act={act} />
        <SprintRow data={data} back={back} act={act} />
        <Line label={t('prj.field.labels')} disabled={disabled} value={issue.labels.join(' ')} onCommit={(text) => change({ labels: text.split(/\s+/).filter(Boolean) })} />
        <Line label={t('prj.field.points')} disabled={disabled} value={issue.points === null ? '' : String(issue.points)} onCommit={(text) => change({ points: text.trim() === '' ? null : Number(text.replace(',', '.')) })} />
        <Planning data={data} change={change} />
        <Catalogue data={data} change={change} />
        <Property label={t('prj.field.reporter')}>
          <Avatar name={detail.reporterName ?? t('prj.deletedUser')} showName />
        </Property>
      </Properties>
    </Stack>
  )
}
