import { Avatar, Button, Checkbox, Form, Row, Select, Stack, Text, TextField, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { patch, post } from './generated.ts'
import { minutesText, parseMinutes, PRIORITIES, useText } from './model.ts'
import type { IssueProps } from './issue.tsx'

type Change = (changes: Record<string, unknown>) => void

function Commit({ label, value, disabled, onCommit }: { label: string; value: string; disabled: boolean; onCommit: (text: string) => void }) {
  const t = useText()
  const [text, setText] = useState(value)
  const [seen, setSeen] = useState(value)
  if (seen !== value) {
    setSeen(value)
    setText(value)
  }
  return (
    <Form onSubmit={() => onCommit(text)}>
      <TextField label={label} value={text} disabled={disabled} onChange={setText} />
      {text !== value ? <Button type="submit">{t('prj.save')}</Button> : null}
    </Form>
  )
}

function Planning({ data, change }: { data: IssueProps['data']; change: Change }) {
  const t = useText()
  const { detail } = data
  const issue = detail.issue
  const disabled = !detail.mayEdit
  const date = (field: 'startDate' | 'dueDate', label: string) => (
    <Commit label={`${label} (YYYY-MM-DD)`} value={issue[field] ?? ''} disabled={disabled} onCommit={(text) => change({ [field]: text.trim() === '' ? null : text.trim() })} />
  )
  const estimate = (field: 'originalEstimate' | 'remainingEstimate', label: string) => (
    <Commit label={label} value={minutesText(detail[field])} disabled={disabled} onCommit={(text) => { const minutes = parseMinutes(text); if (minutes !== undefined) change({ [field]: minutes }) }} />
  )
  return (
    <Stack gap={3}>
      {date('startDate', t('prj.field.startDate'))}
      {date('dueDate', t('prj.field.dueDate'))}
      {estimate('originalEstimate', t('prj.field.estimate'))}
      {estimate('remainingEstimate', t('prj.field.remaining'))}
    </Stack>
  )
}

function Catalogue({ data, change }: { data: IssueProps['data']; change: Change }) {
  const t = useText()
  const { detail, config } = data
  const toggle = (field: 'componentIds' | 'versionIds', id: number, on: boolean) =>
    change({ [field]: on ? [...detail[field], id] : detail[field].filter((entry) => entry !== id) })
  const group = (field: 'componentIds' | 'versionIds', label: string, entries: { id: number; name: string }[]) =>
    entries.length === 0 ? null : (
      <Stack gap={1}>
        <Text tone="muted">{label}</Text>
        {entries.map((entry) => (
          <Checkbox key={entry.id} label={entry.name} disabled={!detail.mayEdit} checked={detail[field].includes(entry.id)} onChange={(on) => toggle(field, entry.id, on)} />
        ))}
      </Stack>
    )
  const custom = config.fields.map((field) => {
    const current = detail.values[String(field.id)]
    const set = (value: string | number | null) => change({ values: { [field.id]: value } })
    if (field.kind === 'select') {
      return (
        <Select key={field.id} label={field.name} disabled={!detail.mayEdit} value={typeof current === 'string' ? current : ''} options={[{ value: '', label: '—' }, ...field.options.map((option) => ({ value: option, label: option }))]} onChange={(value) => set(value === '' ? null : value)} />
      )
    }
    return <Commit key={field.id} label={field.name} disabled={!detail.mayEdit} value={current === undefined || current === null ? '' : String(current)} onCommit={(text) => set(text.trim() === '' ? null : field.kind === 'number' ? Number(text.replace(',', '.')) : text)} />
  })
  return (
    <Stack gap={3}>
      {group('componentIds', t('prj.field.components'), config.components)}
      {group('versionIds', t('prj.field.versions'), config.versions.filter((version) => !version.archived || detail.versionIds.includes(version.id)))}
      {custom}
    </Stack>
  )
}

function SprintField({ data, back, act }: { data: IssueProps['data']; back: string; act: ReturnType<typeof useAct>['act'] }) {
  const t = useText()
  const { detail, config } = data
  const issue = detail.issue
  const level = config.types.find((type) => type.id === issue.typeId)?.level
  if (data.project.kind !== 'scrum' || level !== 1) return null
  return (
    <Select
      label={t('prj.field.sprint')}
      disabled={!detail.mayEdit}
      value={issue.sprintId === null ? '' : String(issue.sprintId)}
      options={[{ value: '', label: t('prj.backlog.title') }, ...config.sprints.map((sprint) => ({ value: String(sprint.id), label: sprint.name }))]}
      onChange={(value) => void act('post', post(`/issues/${issue.id}/move`), { to: { sprintId: value === '' ? null : Number(value) }, back })}
    />
  )
}

export function Fields({ data, back }: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const { detail, config, people } = data
  const issue = detail.issue
  const disabled = !detail.mayEdit
  const change: Change = (changes) => void act('patch', patch(`/issues/${issue.id}`), { patch: changes, back })
  const statuses = [issue.statusId, ...detail.transitions.map((transition) => transition.toStatusId)]
  const options = config.statuses.filter((status) => statuses.includes(status.id)).map((status) => ({ value: String(status.id), label: status.name }))
  const known = people.map((person) => ({ value: person.id, label: person.name }))
  const assignee = issue.assigneeId ?? ''
  const current = assignee === '' || known.some((entry) => entry.value === assignee) ? [] : [{ value: assignee, label: issue.assigneeName ?? t('prj.deletedUser') }]
  return (
    <Stack gap={3}>
      {error ? <Text tone="danger">{error}</Text> : null}
      <Select label={t('prj.field.status')} disabled={disabled} value={String(issue.statusId)} options={options} onChange={(value) => void act('post', post(`/issues/${issue.id}/move`), { to: { statusId: Number(value) }, back })} />
      <SprintField data={data} back={back} act={act} />
      <Select label={t('prj.field.assignee')} disabled={disabled} value={assignee} options={[{ value: '', label: t('prj.unassigned') }, ...known, ...current]} onChange={(value) => change({ assigneeId: value === '' ? null : value })} />
      <Select label={t('prj.field.priority')} disabled={disabled} value={String(issue.priority)} options={PRIORITIES.map((entry) => ({ value: String(entry.value), label: t(entry.key) }))} onChange={(value) => change({ priority: Number(value) })} />
      <Commit label={t('prj.field.labels')} disabled={disabled} value={issue.labels.join(' ')} onCommit={(text) => change({ labels: text.split(/\s+/).filter(Boolean) })} />
      <Commit label={t('prj.field.points')} disabled={disabled} value={issue.points === null ? '' : String(issue.points)} onCommit={(text) => change({ points: text.trim() === '' ? null : Number(text.replace(',', '.')) })} />
      <Planning data={data} change={change} />
      <Catalogue data={data} change={change} />
      <Row gap={2}>
        <Text tone="muted">{t('prj.field.reporter')}</Text>
        <Avatar name={detail.reporterName ?? t('prj.deletedUser')} showName />
      </Row>
    </Stack>
  )
}
