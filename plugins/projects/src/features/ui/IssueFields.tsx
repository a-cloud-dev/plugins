import { useState } from 'react'
import type { IssueDetailView, IssuePatchRequest, MentionPerson } from '@/types/api'
import { DateField, Dot, InlineInput, MultiSelectField, Properties, Property, Select } from '@/ui/kit'
import { useLoadOnChange } from '@/ui/hooks/useLoadOnChange'
import { useLocale } from '@/i18n'
import { projectsApi } from '../data/projectsApi'
import { act, attempt } from '../model/act'
import { minutesText, parseMinutes } from '../model/format'
import { PRIORITIES, statusSignal } from '../model/meta'
import { useScope } from '../state/context'
import { Person, PriorityIcon } from './Glyphs'

type Props = { detail: IssueDetailView }

const EMPTY = '\u2014'

function Row({ label, children }: { label: string; children: React.ReactNode }) {
  return <Property label={label}>{children}</Property>
}

function Commit({ label, value, disabled, onCommit }: { label: string; value: string; disabled: boolean; onCommit: (text: string) => void }) {
  return <InlineInput variant="plain" width="100%" label={label} placeholder={EMPTY} defaultValue={value} key={value} readOnly={disabled} onBlur={(event) => { if (event.target instanceof HTMLInputElement && event.target.value !== value) onCommit(event.target.value) }} onKeyDown={(event) => { if (event.key === 'Enter' && event.target instanceof HTMLInputElement) event.target.blur() }} />
}

export function IssueFields({ detail }: Props) {
  const { t, project, config, canEdit, lookup } = useScope()
  const locale = useLocale()
  const [people, setPeople] = useState<MentionPerson[]>([])
  const issue = detail.issue
  useLoadOnChange(String(project.id), () => void attempt(() => projectsApi.people(project.id, '')).then((found) => setPeople(found ?? [])))
  const patch = (body: IssuePatchRequest) => void act(() => projectsApi.patch(issue.id, body))
  const editable = canEdit && detail.mayEdit
  const target = detail.transitions.map((transition) => lookup.status(transition.toStatusId)).filter((status) => status !== undefined)
  const statuses = [lookup.status(issue.statusId), ...target.filter((status) => status.id !== issue.statusId)].filter((status) => status !== undefined)
  const assignee = issue.assigneeId === null ? 'none' : String(issue.assigneeId)
  const peopleOptions = [{ value: 'none', label: t('prj.unassigned'), text: t('prj.unassigned'), icon: <Person name={null} id={null} size={20} /> }, ...people.map((person) => ({ value: String(person.id), label: person.displayName, text: person.displayName, icon: <Person name={person.displayName} id={person.id} size={20} /> }))]
  const minutes = (label: string, value: number | null, field: 'originalEstimate' | 'remainingEstimate') => (
    <Row label={label}><Commit label={label} value={minutesText(value)} disabled={!editable} onCommit={(text) => { const parsed = parseMinutes(text); if (parsed !== undefined) patch({ [field]: parsed }) }} /></Row>
  )
  return (
    <Properties>
      <Row label={t('prj.field.status')}><Select property label={t('prj.field.status')} value={String(issue.statusId)} options={statuses.map((status) => ({ value: String(status.id), label: status.name, text: status.name, icon: <Dot signal={statusSignal(status, config.statuses)} /> }))} onChange={(value) => void act(() => projectsApi.move(issue.id, { statusId: Number(value) }))} /></Row>
      <Row label={t('prj.field.assignee')}><Select property label={t('prj.field.assignee')} value={assignee} options={peopleOptions.some((o) => o.value === assignee) ? peopleOptions : [...peopleOptions, { value: assignee, label: issue.assigneeName ?? '', text: issue.assigneeName ?? '', icon: <Person name={issue.assigneeName} id={issue.assigneeId} size={20} /> }]} onChange={(value) => patch({ assigneeId: value === 'none' ? null : Number(value) })} /></Row>
      <Row label={t('prj.field.priority')}><Select property label={t('prj.field.priority')} value={String(issue.priority)} options={PRIORITIES.map((p) => ({ value: String(p.value), label: t(p.key), text: t(p.key), icon: <PriorityIcon value={p.value} /> }))} onChange={(value) => patch({ priority: Number(value) })} /></Row>
      <Row label={t('prj.field.labels')}><Commit label={t('prj.field.labels')} value={issue.labels.join(' ')} disabled={!editable} onCommit={(text) => patch({ labels: text.split(/\s+/).filter(Boolean) })} /></Row>
      <Row label={t('prj.field.points')}><Commit label={t('prj.field.points')} value={issue.points === null ? '' : String(issue.points)} disabled={!editable} onCommit={(text) => patch({ points: text.trim() === '' ? null : Number(text.replace(',', '.')) })} /></Row>
      <Row label={t('prj.field.startDate')}><DateField plain placeholder={EMPTY} locale={locale} label={t('prj.field.startDate')} value={issue.startDate} onChange={(iso) => patch({ startDate: iso })} openLabel={t('prj.pickDate')} /></Row>
      <Row label={t('prj.field.dueDate')}><DateField plain placeholder={EMPTY} locale={locale} label={t('prj.field.dueDate')} value={issue.dueDate} onChange={(iso) => patch({ dueDate: iso })} openLabel={t('prj.pickDate')} /></Row>
      {minutes(t('prj.field.estimate'), detail.originalEstimate, 'originalEstimate')}
      {minutes(t('prj.field.remaining'), detail.remainingEstimate, 'remainingEstimate')}
      {config.components.length > 0 ? <Row label={t('prj.field.components')}><MultiSelectField hideLabel label={t('prj.field.components')} disabled={!editable} options={config.components.map((c) => ({ id: String(c.id), label: c.name }))} value={detail.componentIds.map(String)} onChange={(ids) => patch({ componentIds: ids.map(Number) })} /></Row> : null}
      {config.versions.length > 0 ? <Row label={t('prj.field.versions')}><MultiSelectField hideLabel label={t('prj.field.versions')} disabled={!editable} options={config.versions.filter((v) => !v.archived || detail.versionIds.includes(v.id)).map((v) => ({ id: String(v.id), label: v.archived ? `${v.name} (${t('prj.release.archived')})` : v.name }))} value={detail.versionIds.map(String)} onChange={(ids) => patch({ versionIds: ids.map(Number) })} /></Row> : null}
      {config.fields.map((field) => {
        const current = detail.values[String(field.id)]
        return (
          <Row key={field.id} label={field.name}>
            {field.kind === 'select' ? (
              <Select property label={field.name} value={typeof current === 'string' ? current : ''} options={[{ value: '', label: '–', text: '' }, ...field.options.map((o) => ({ value: o, label: o, text: o }))]} onChange={(value) => patch({ values: { [field.id]: value === '' ? null : value } })} />
            ) : (
              <Commit label={field.name} value={current === undefined || current === null ? '' : String(current)} disabled={!editable} onCommit={(text) => patch({ values: { [field.id]: text.trim() === '' ? null : field.kind === 'number' ? Number(text) : text } })} />
            )}
          </Row>
        )
      })}
      <Row label={t('prj.field.reporter')}><span className="flex px-2">{detail.reporterName ? <Person name={detail.reporterName} id={null} size={20} showName /> : <span className="text-sm">{t('prj.deletedUser')}</span>}</span></Row>
    </Properties>
  )
}
