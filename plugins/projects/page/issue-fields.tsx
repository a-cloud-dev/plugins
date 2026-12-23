import { Avatar, Button, Callout, DateField, MultiSelectField, Properties, Property, Row, Select, Stack, Text, TextField, useRemember } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { patch, post } from './generated.ts'
import { minutesText, parseMinutes, PRIORITIES, priorityMark, statusSignal, useText } from './model.ts'
import type { IssueProps } from './issue.tsx'
import type { Config } from './types.ts'

type Change = (changes: Record<string, unknown>) => void

type Rows = { data: IssueProps['data']; change: Change }

type Entry = { id: string; empty: boolean; row: ReturnType<typeof Line> }

function Line({ label, value, disabled, onCommit }: { label: string; value: string; disabled: boolean; onCommit: (text: string) => void }) {
  return (
    <Property label={label}>
      <TextField label={label} value={value} placeholder="—" disabled={disabled} onCommit={onCommit} />
    </Property>
  )
}

function numberOf(text: string): number | null {
  return text.trim() === '' ? null : Number(text.replace(',', '.'))
}

function planning({ data, change }: Rows, t: (key: string) => string): Entry[] {
  const { detail } = data
  const issue = detail.issue
  const disabled = !detail.mayEdit
  const line = (id: string, label: string, value: string, onCommit: (text: string) => void): Entry => ({ id, empty: value === '', row: <Line key={id} label={t(label)} value={value} disabled={disabled} onCommit={onCommit} /> })
  const date = (id: 'startDate' | 'dueDate'): Entry => ({
    id,
    empty: issue[id] === null,
    row: (
      <Property key={id} label={t(`prj.field.${id}`)}>
        <DateField label={t(`prj.field.${id}`)} value={issue[id] ?? ''} disabled={disabled} onChange={(value) => change({ [id]: value === '' ? null : value })} />
      </Property>
    ),
  })
  const time = (id: 'originalEstimate' | 'remainingEstimate', label: string) =>
    line(id, label, minutesText(detail[id]), (text) => {
      const minutes = parseMinutes(text)
      if (minutes !== undefined) change({ [id]: minutes })
    })
  return [
    line('labels', 'prj.field.labels', issue.labels.join(' '), (text) => change({ labels: text.split(/\s+/).filter(Boolean) })),
    line('points', 'prj.field.points', issue.points === null ? '' : String(issue.points), (text) => change({ points: numberOf(text) })),
    date('startDate'),
    date('dueDate'),
    time('originalEstimate', 'prj.field.estimate'),
    time('remainingEstimate', 'prj.field.remaining'),
  ]
}

function catalogue({ data, change }: Rows, t: (key: string) => string): Entry[] {
  const { detail, config } = data
  const group = (id: 'componentIds' | 'versionIds', label: string, entries: { id: number; name: string }[]): Entry[] =>
    entries.length === 0 ? [] : [{
      id,
      empty: detail[id].length === 0,
      row: (
        <Property key={id} label={label}>
          <MultiSelectField label={label} disabled={!detail.mayEdit} values={detail[id].map(String)} options={entries.map((entry) => ({ value: String(entry.id), label: entry.name }))} onChange={(values) => change({ [id]: values.map(Number) })} />
        </Property>
      ),
    }]
  return [
    ...group('componentIds', t('prj.field.components'), config.components),
    ...group('versionIds', t('prj.field.versions'), config.versions.filter((version) => !version.archived || detail.versionIds.includes(version.id))),
    ...config.fields.map((field) => ({ id: `field${field.id}`, empty: (detail.values[String(field.id)] ?? '') === '', row: <Custom key={field.id} field={field} data={data} change={change} /> })),
  ]
}

function Custom({ field, data, change }: Rows & { field: Config['fields'][number] }) {
  const current = data.detail.values[String(field.id)]
  const value = current === undefined || current === null ? '' : String(current)
  const set = (next: string | number | null) => change({ values: { [field.id]: next } })
  const disabled = !data.detail.mayEdit
  const plain = (next: string) => set(next === '' ? null : next)
  if (field.kind === 'select' || field.kind === 'date') {
    return (
      <Property label={field.name}>
        {field.kind === 'date' ? <DateField label={field.name} disabled={disabled} value={value} onChange={plain} /> : <Select label={field.name} disabled={disabled} value={value} options={[{ value: '', label: '—' }, ...field.options.map((option) => ({ value: option, label: option }))]} onChange={plain} />}
      </Property>
    )
  }
  return <Line label={field.name} disabled={disabled} value={value} onCommit={(text) => set(field.kind === 'number' ? numberOf(text) : text.trim() === '' ? null : text)} />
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

export function StatusChoice({ data, back }: Pick<IssueProps, 'data' | 'back'>) {
  const t = useText()
  const { act, error } = useAct()
  const { detail, config } = data
  const issue = detail.issue
  const allowed = [issue.statusId, ...detail.transitions.map((transition) => transition.toStatusId)]
  const statuses = config.statuses.filter((status) => allowed.includes(status.id)).map((status) => ({ value: String(status.id), label: status.name, signal: statusSignal(status, config.statuses) }))
  return (
    <>
      <Select compact label={t('prj.field.status')} disabled={!detail.mayEdit} value={String(issue.statusId)} options={statuses} onChange={(value) => void act('post', post(`/issues/${issue.id}/move`), { to: { statusId: Number(value) }, back })} />
      {error ? <Callout tone="danger">{error}</Callout> : null}
    </>
  )
}

function Choices({ data, change }: Rows) {
  const t = useText()
  const { detail, people } = data
  const issue = detail.issue
  const disabled = !detail.mayEdit
  const face = (name: string) => ({ kind: 'avatar', name }) as const
  const assignee = issue.assigneeId ?? ''
  const known = people.map((person) => ({ value: person.id, label: person.name, mark: face(person.name) }))
  const gone = issue.assigneeName ?? t('prj.deletedUser')
  const current = assignee === '' || known.some((entry) => entry.value === assignee) ? [] : [{ value: assignee, label: gone, mark: face(gone) }]
  const unassigned = { value: '', label: t('prj.unassigned'), mark: { kind: 'avatar', label: t('prj.unassigned') } as const }
  const priorities = PRIORITIES.map((entry) => ({ value: String(entry.value), label: t(entry.key), mark: priorityMark(entry.value, t(entry.key)) }))
  return (
    <>
      <Property label={t('prj.field.assignee')}>
        <Select label={t('prj.field.assignee')} search={people.length > 12} disabled={disabled} value={assignee} options={[unassigned, ...known, ...current]} onChange={(value) => change({ assigneeId: value === '' ? null : value })} />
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
  const [all, setAll] = useRemember(false, 'all-fields')
  const { detail } = data
  const change: Change = (changes) => void act('patch', patch(`/issues/${detail.issue.id}`), { patch: changes, back })
  const entries = [...planning({ data, change }, t), ...catalogue({ data, change }, t)]
  const empty = entries.filter((entry) => entry.empty)
  return (
    <Stack gap={2}>
      {error ? <Callout tone="danger">{error}</Callout> : null}
      <Properties label={detail.issue.key}>
        <Choices data={data} change={change} />
        <SprintRow data={data} back={back} act={act} />
        <Property label={t('prj.field.reporter')}>
          <Avatar name={detail.reporterName ?? t('prj.deletedUser')} showName />
        </Property>
        {entries.filter((entry) => !entry.empty).map((entry) => entry.row)}
        {all ? empty.map((entry) => entry.row) : null}
      </Properties>
      {empty.length > 0 && detail.mayEdit ? <Row gap={2}><Button variant="text" onPress={() => setAll(!all)}>{all ? t('prj.issue.fewerFields') : t('prj.issue.moreFields', { n: empty.length })}</Button></Row> : null}
    </Stack>
  )
}
