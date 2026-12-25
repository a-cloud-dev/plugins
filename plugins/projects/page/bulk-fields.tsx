import { DateField, Dialog, Form, MultiSelectField, Select, Text, TextField, useState, type Mark } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { numberOf, PRIORITIES, resolutionName, RESOLUTIONS, useText } from './model.ts'
import { titleOf } from './own-columns.ts'
import type { Change } from './moving.ts'
import { OwnInput, TYPED, type OwnValue } from './own-field.tsx'
import { useTeams } from './picks.ts'
import type { Config, Person } from './types.ts'

const MANY = 12
const OWN = 'own:'
const NEVER_EMPTY = ['status', 'type', 'priority', 'resolution']

type Draft = Record<string, OwnValue>

type Choice = { value: string; label: string; mark?: Mark }

export function changeOf(chosen: readonly string[], draft: Draft, config: Pick<Config, 'fields'>): Change {
  const text = (id: string) => String(draft[id] ?? '').trim()
  const idOf = (id: string) => (text(id) === '' ? null : Number(text(id)))
  const own = chosen.filter((id) => id.startsWith(OWN)).map((id) => {
    const field = config.fields.find((entry) => `${OWN}${entry.id}` === id)
    const value = draft[id] ?? null
    return [id.slice(OWN.length), field?.kind === 'number' ? numberOf(String(value ?? '')) : value === '' ? null : value] as const
  })
  const parts: Record<string, () => Change['patch']> = {
    type: () => (idOf('type') === null ? {} : { typeId: Number(text('type')) }),
    priority: () => (idOf('priority') === null ? {} : { priority: Number(text('priority')) }),
    assignee: () => ({ assigneeId: text('assignee') || null }),
    resolution: () => (text('resolution') === '' ? {} : { resolution: text('resolution') }),
    affectedVersions: () => ({ affectedIds: [draft['affectedVersions'] ?? []].flat().map(Number) }),
    team: () => ({ teamId: idOf('team') }),
    dueDate: () => ({ dueDate: text('dueDate') || null }),
    startDate: () => ({ startDate: text('startDate') || null }),
    points: () => ({ points: numberOf(text('points')) }),
  }
  const patch = { ...Object.assign({}, ...chosen.map((id) => parts[id]?.() ?? {})), ...(own.length > 0 ? { values: Object.fromEntries(own) } : {}) }
  return {
    ...(chosen.includes('status') && text('status') !== '' ? { statusId: Number(text('status')) } : {}),
    ...(chosen.includes('sprint') ? { sprintId: idOf('sprint') } : {}),
    ...(Object.keys(patch).length > 0 ? { patch } : {}),
  }
}

type FieldsProps = { config: Config; people: Person[]; scrum: boolean; onApply: (change: Change) => void; onClose: () => void }

export function BulkFields({ config, people, scrum, onApply, onClose }: FieldsProps) {
  const t = useText()
  const [chosen, setChosen] = useState<string[]>([])
  const [draft, setDraft] = useState<Draft>({})
  const set = (id: string, value: OwnValue) => setDraft({ ...draft, [id]: value })
  const named = (entries: { id: number; name: string }[]): Choice[] => entries.map((entry) => ({ value: String(entry.id), label: entry.name }))
  const teams = useTeams()
  const lists: Record<string, Choice[]> = {
    status: named(config.statuses),
    type: named(config.types.filter((type) => type.level === 1)),
    priority: PRIORITIES.map(({ value, key }) => ({ value: String(value), label: t(key) })),
    resolution: RESOLUTIONS.map((value) => ({ value, label: resolutionName(value, t) })),
    assignee: [{ value: '', label: t('prj.unassigned') }, ...people.map((person): Choice => ({ value: person.id, label: person.name, mark: { kind: 'avatar', name: person.name } }))],
    ...(teams.length > 0 ? { team: [{ value: '', label: t('prj.team.none') }, ...named(teams)] } : {}),
    ...(scrum ? { sprint: [{ value: '', label: t('prj.backlog.title') }, ...named(config.sprints)] } : {}),
  }
  const versions = named(config.versions.filter((version) => !version.archived))
  const plain = [...Object.keys(lists), 'dueDate', 'startDate', 'points', ...(versions.length > 0 ? ['affectedVersions'] : [])]
  const offered = [...plain.map((id) => ({ value: id, label: t(`prj.field.${id}`) })), ...config.fields.map((field) => ({ value: `${OWN}${field.id}`, label: titleOf(field) }))]
  const input = (id: string) => {
    const label = offered.find((entry) => entry.value === id)?.label ?? id
    const value = String(draft[id] ?? '')
    const field = config.fields.find((entry) => `${OWN}${entry.id}` === id)
    if (field && !TYPED.includes(field.kind)) return <OwnInput key={id} field={field} people={people} value={draft[id]} onChange={(next) => set(id, next)} />
    if (id === 'affectedVersions') return <MultiSelectField key={id} label={label} values={[draft[id] ?? []].flat().map(String)} options={versions} onChange={(next) => set(id, next)} />
    const list = lists[id]
    if (list) return <Select key={id} label={label} search={list.length > MANY} value={value} options={list.some((entry) => entry.value === '') ? list : [{ value: '', label: '—' }, ...list]} onChange={(next) => set(id, next)} />
    if (id === 'dueDate' || id === 'startDate') return <DateField key={id} label={label} value={value} onChange={(next) => set(id, next)} />
    return <TextField key={id} label={label} maxLength={2000} value={value} onChange={(next) => set(id, next)} />
  }
  const change = changeOf(chosen, draft, config)
  const isOpen = chosen.some((id) => NEVER_EMPTY.includes(id) && (draft[id] ?? '') === '')
  return (
    <Dialog title={t('prj.bulk.fields')} open onClose={onClose}>
      <Form onSubmit={() => onApply(change)}>
        <MultiSelectField label={t('prj.bulk.fields.which')} values={chosen} options={offered} onChange={setChosen} />
        {chosen.map(input)}
        {chosen.length > 0 ? <Text tone="muted" size="small">{t('prj.bulk.fields.hint')}</Text> : null}
        <Buttons label={t('prj.bulk.apply')} disabled={isOpen || Object.keys(change).length === 0} onClose={onClose} />
      </Form>
    </Dialog>
  )
}
