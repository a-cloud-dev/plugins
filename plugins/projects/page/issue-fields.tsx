import { Button, Callout, DateField, Properties, Property, Row, Select, Stack, Text, TextField, useRemember } from '@a-cloud/ui'
import { Several } from './several.tsx'
import { useAct } from './act.ts'
import { Labels } from './issue-labels.tsx'
import { GoalsRow, ParentRow, PersonRow, PersonSelect, Tracked, SecurityRow, TeamRow, TypeRow, WatcherRow } from './issue-people.tsx'
import { titleOf } from './own-columns.ts'
import { OwnInput } from './own-field.tsx'
import { patch, post } from './generated.ts'
import { dateTime, minutesText, numberOf, parseMinutes, PRIORITIES, priorityMark, resolutionName, RESOLUTIONS, statusSignal, useText, decimal } from './model.ts'
import { usePicks } from './picks.ts'
import type { IssueProps } from './issue.tsx'
import type { OwnField } from './types.ts'

type Change = (changes: Record<string, unknown>) => unknown

type Rows = { data: IssueProps['data']; change: Change }

type Entry = { id: string; empty: boolean; row: ReturnType<typeof Line> }

function Line({ label, value, disabled, onCommit }: { label: string; value: string; disabled: boolean; onCommit: (text: string) => void }) {
  return (
    <Property label={label}>
      <TextField label={label} value={value} placeholder="—" disabled={disabled} onCommit={onCommit} />
    </Property>
  )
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
    line('points', 'prj.field.points', issue.points === null ? '' : decimal(issue.points, t), (text) => change({ points: numberOf(text) })),
    date('startDate'),
    date('dueDate'),
    time('originalEstimate', 'prj.field.estimate'),
    time('remainingEstimate', 'prj.field.remaining'),
  ]
}

function catalogue({ data, change }: Rows, t: (key: string) => string): Entry[] {
  const { detail, config } = data
  const group = (name: string, id: 'componentIds' | 'versionIds' | 'affectedIds', label: string, entries: { id: number; name: string }[]): Entry[] =>
    entries.length === 0 ? [] : [{
      id: name,
      empty: detail[id].length === 0,
      row: (
        <Property key={id} label={label}>
          <Several label={label} disabled={!detail.mayEdit} values={detail[id].map(String)} options={entries.map((entry) => ({ value: String(entry.id), label: entry.name }))} onChange={(values) => change({ [id]: values.map(Number) })} />
        </Property>
      ),
    }]
  const versions = (held: number[]) => config.versions.filter((version) => !version.archived || held.includes(version.id))
  return [
    ...group('components', 'componentIds', t('prj.field.components'), config.components),
    ...group('fixVersions', 'versionIds', t('prj.field.versions'), versions(detail.versionIds)),
    ...group('affectedVersions', 'affectedIds', t('prj.field.affectedVersions'), versions(detail.affectedIds)),
    ...config.fields.map((field) => ({ id: `field:${field.id}`, empty: (detail.values[String(field.id)] ?? '') === '', row: <Custom key={field.id} field={field} data={data} change={change} /> })),
  ]
}

function Custom({ field, data, change }: Rows & { field: OwnField }) {
  const { detail, people } = data
  return (
    <Property label={titleOf(field)}>
      <OwnInput field={field} people={people} disabled={!detail.mayEdit} value={detail.values[String(field.id)]} onChange={(value) => change({ values: { [field.id]: value } })} />
    </Property>
  )
}

function SprintRow({ data, back, act }: { data: IssueProps['data']; back: string; act: ReturnType<typeof useAct>['act'] }) {
  const t = useText()
  const { detail, config } = data
  const issue = detail.issue
  const level = config.types.find((type) => type.id === issue.typeId)?.level
  if (data.project.kind !== 'scrum' || level !== 1) return null
  const isClosed = issue.sprintId !== null && !config.sprints.some((sprint) => sprint.id === issue.sprintId)
  const held = isClosed ? [{ value: String(issue.sprintId), label: detail.sprintName ?? '' }] : []
  return (
    <Property label={t('prj.field.sprint')}>
      <Select
        label={t('prj.field.sprint')}
        disabled={!detail.mayEdit}
        value={issue.sprintId === null ? '' : String(issue.sprintId)}
        options={[{ value: '', label: t('prj.backlog.title') }, ...held, ...config.sprints.map((sprint) => ({ value: String(sprint.id), label: sprint.name }))]}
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

export function PersonChoice({ data, back }: Pick<IssueProps, 'data' | 'back'>) {
  const t = useText()
  const { act, error } = useAct()
  const { issue, mayEdit } = data.detail
  return (
    <>
      <PersonSelect data={data} compact disabled={!mayEdit} label={t('prj.field.assignee')} value={issue.assigneeId ?? ''} name={issue.assigneeName} empty={t('prj.unassigned')} onChange={(person) => void act('patch', patch(`/issues/${issue.id}`), { patch: { assigneeId: person === '' ? null : person }, back })} />
      {error ? <Callout tone="danger">{error}</Callout> : null}
    </>
  )
}

function Choices({ data, change, full }: Rows & { full: boolean }) {
  const t = useText()
  const { issue, mayEdit, resolution } = data.detail
  const resolutions = [...new Set([...RESOLUTIONS, resolution ?? 'Done'])].map((value) => ({ value, label: resolutionName(value, t) }))
  const priorities = PRIORITIES.map((entry) => ({ value: String(entry.value), label: t(entry.key), mark: priorityMark(entry.value, t(entry.key)) }))
  return (
    <>
      {full ? <PersonRow data={data} label={t('prj.field.assignee')} value={issue.assigneeId ?? ''} name={issue.assigneeName} empty={t('prj.unassigned')} onChange={(value) => change({ assigneeId: value === '' ? null : value })} /> : null}
      <Property label={t('prj.field.priority')}>
        <Select label={t('prj.field.priority')} disabled={!mayEdit} value={String(issue.priority)} options={priorities} onChange={(value) => change({ priority: Number(value) })} />
      </Property>
      {resolution === null ? null : (
        <Property label={t('prj.field.resolution')}>
          <Select label={t('prj.field.resolution')} disabled={!mayEdit} value={resolution} options={resolutions} onChange={(value) => change({ resolution: value })} />
        </Property>
      )}
    </>
  )
}

const MAIN = ['labels', 'points']

export function Fields({ data, back, full = false }: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const [all, setAll] = useRemember(false, 'all-fields')
  const { detail, config, me } = data
  const { issue } = detail
  const picks = usePicks(issue.id, detail.mayEdit)
  const change: Change = (changes) => act('patch', patch(`/issues/${issue.id}`), { patch: changes, back })
  const hidden = config.types.find((type) => type.id === issue.typeId)?.layout?.hidden ?? []
  const isHidden = (id: string) => hidden.includes(id === 'remainingEstimate' ? 'originalEstimate' : id)
  const entries: Entry[] = [
    { id: 'labels', empty: issue.labels.length === 0, row: <Labels key="labels" value={issue.labels} known={picks.labels} disabled={!detail.mayEdit} onChange={(labels) => change({ labels })} /> },
    ...planning({ data, change }, t),
    ...(detail.goals.length > 0 ? [{ id: 'goals', empty: false, row: <GoalsRow key="goals" goals={detail.goals} /> }] : []),
    ...(detail.timeSpent > 0 ? [{ id: 'tracked', empty: false, row: <Tracked key="tracked" detail={detail} /> }] : []),
    ...catalogue({ data, change }, t),
    ...(config.security.length === 0 ? [] : [{ id: 'security', empty: issue.securityId === null, row: <SecurityRow key="security" data={data} change={change} /> }]),
    ...(picks.teams.length === 0 && issue.teamId === null ? [] : [{ id: 'team', empty: issue.teamId === null, row: <TeamRow key="team" data={data} picks={picks} change={change} /> }]),
    { id: 'watchers', empty: detail.watchers.every((person) => person.id === me), row: <WatcherRow key="watchers" data={data} back={back} act={act} /> },
    { id: 'type', empty: true, row: <TypeRow key="type" data={data} change={change} /> },
  ].filter((entry) => !entry.empty || !isHidden(entry.id))
  const isAside = (entry: Entry) => entry.empty && !(detail.mayEdit && MAIN.includes(entry.id))
  const empty = entries.filter(isAside)
  return (
    <Stack gap={2}>
      {error ? <Callout tone="danger">{error}</Callout> : null}
      <Properties label={issue.key}>
        <Choices data={data} change={change} full={full} />
        <ParentRow data={data} picks={picks} change={change} />
        <SprintRow data={data} back={back} act={act} />
        <PersonRow data={data} label={t('prj.field.reporter')} value={issue.reporterId ?? ''} name={detail.reporterName} onChange={(reporterId) => change({ reporterId })} />
        {entries.filter((entry) => !isAside(entry)).map((entry) => entry.row)}
        {all ? empty.map((entry) => entry.row) : null}
      </Properties>
      {empty.length > 0 && detail.mayEdit ? <Row gap={2}><Button variant="text" onPress={() => setAll(!all)}>{all ? t('prj.issue.fewerFields') : t('prj.issue.moreFields', { n: empty.length })}</Button></Row> : null}
      <Text tone="muted" size="small">{t('prj.issue.dates', { created: dateTime(issue.createdAt, t), updated: dateTime(issue.updatedAt, t) })}</Text>
    </Stack>
  )
}
