import { List, Property, ProgressBar, Select, Stack, Text, type ComponentProps } from '@a-cloud/ui'
import { ListItem } from './fitting.tsx'
import { Several } from './several.tsx'
import { goalsAddress } from './address.ts'
import { get, put } from './generated.ts'
import type { useAct } from './act.ts'
import type { IssueProps } from './issue.tsx'
import { labelSignal, minutesText, typeMark, useText } from './model.ts'
import type { Picks } from './picks.ts'

type RowProps = { data: IssueProps['data']; change: (changes: Record<string, unknown>) => void }

type Option = ComponentProps<'Select'>['options'][number]

const MANY = 12

export function securityOptions(levels: { id: number; name: string }[], t: (key: string) => string): Option[] {
  const lock = { kind: 'icon', icon: 'lock', label: '' } as const
  return [{ value: '', label: t('prj.security.everyone') }, ...levels.map((level) => ({ value: String(level.id), label: level.name, mark: lock }))]
}

type PersonProps = { data: IssueProps['data']; label: string; value: string; name: string | null; empty?: string; compact?: boolean; disabled: boolean; onChange: (person: string) => void }

export function PersonSelect({ data, label, value, name, empty, compact = false, disabled, onChange }: PersonProps) {
  const t = useText()
  const option = (id: string, shown: string): Option => ({ value: id, label: shown, mark: { kind: 'avatar', name: shown } })
  const known = data.people.map((person) => option(person.id, person.name))
  const isKnown = known.some((entry) => entry.value === value)
  const gone = isKnown || (value === '' && empty !== undefined) ? [] : [option(value, name ?? t('prj.deletedUser'))]
  const none: Option[] = empty === undefined ? [] : [{ value: '', label: empty, mark: { kind: 'avatar', label: empty } }]
  return <Select label={label} compact={compact} search={!compact && known.length > MANY} disabled={disabled} value={value} options={[...none, ...gone, ...known]} onChange={onChange} />
}

export function GoalsRow({ goals }: { goals: IssueProps['data']['detail']['goals'] }) {
  const t = useText()
  return (
    <Property label={t('prj.nav.goals')}>
      <List label={t('prj.nav.goals')}>
        {goals.map((goal) => <ListItem key={goal.id} title={goal.name.slice(0, 200)} to={get(goalsAddress(['done', 'dropped'].includes(goal.state), goal.id))} />)}
      </List>
    </Property>
  )
}

export function PersonRow(props: Omit<PersonProps, 'disabled'>) {
  return (
    <Property label={props.label}>
      <PersonSelect {...props} disabled={!props.data.detail.mayEdit} />
    </Property>
  )
}

export function ParentRow({ data, picks, change }: RowProps & { picks: Picks }) {
  const t = useText()
  const { issue, mayEdit } = data.detail
  const level = data.config.types.find((type) => type.id === issue.typeId)?.level ?? 1
  if (level === 0 || (!mayEdit && issue.parentId === null)) return null
  const option = (parent: { id: number; key: string; summary: string }): Option => ({ value: String(parent.id), label: `${parent.summary || parent.key} (${parent.key})`.slice(-500), signal: labelSignal(parent.key) })
  const own = issue.parentId === null || picks.parents.some((parent) => parent.id === issue.parentId) ? [] : [option({ id: issue.parentId, key: issue.parentKey ?? '', summary: issue.parentSummary ?? '' })]
  const none = level === 2 ? [] : [{ value: '', label: t('prj.unassigned.parent') }]
  const options = [...none, ...own, ...picks.parents.map(option)]
  return (
    <Property label={t('prj.field.parent')}>
      <Select label={t('prj.field.parent')} search={options.length > MANY} disabled={!mayEdit} value={issue.parentId === null ? '' : String(issue.parentId)} options={options} onChange={(value) => change({ parentId: value === '' ? null : Number(value) })} />
    </Property>
  )
}

export function TypeRow({ data, change }: RowProps) {
  const t = useText()
  const { types } = data.config
  const own = types.find((type) => type.id === data.detail.issue.typeId)
  const offered = types.filter((type) => type.level === own?.level)
  return (
    <Property label={t('prj.field.type')}>
      <Select label={t('prj.field.type')} disabled={!data.detail.mayEdit || offered.length < 2} value={String(own?.id ?? '')} options={offered.map((type) => ({ value: String(type.id), label: type.name, mark: typeMark(type) }))} onChange={(value) => change({ typeId: Number(value) })} />
    </Property>
  )
}

export function SecurityRow({ data, change }: RowProps) {
  const t = useText()
  const { detail, config } = data
  const { issue } = detail
  const isSubtask = config.types.find((type) => type.id === issue.typeId)?.level === 2
  return (
    <Property label={t('prj.field.security')}>
      <Select label={t('prj.field.security')} disabled={!detail.mayEdit || isSubtask} value={issue.securityId === null ? '' : String(issue.securityId)} options={securityOptions(config.security, t)} onChange={(value) => change({ securityId: value === '' ? null : Number(value) })} />
    </Property>
  )
}

export function TeamRow({ data, picks, change }: RowProps & { picks: Picks }) {
  const t = useText()
  const { issue, mayEdit } = data.detail
  const own = issue.teamId === null || picks.teams.some((team) => team.id === issue.teamId) ? [] : [{ id: issue.teamId, name: issue.teamName ?? '' }]
  const options = [{ value: '', label: t('prj.team.none') }, ...[...own, ...picks.teams].map((team) => ({ value: String(team.id), label: team.name }))]
  return (
    <Property label={t('prj.field.team')}>
      <Select label={t('prj.field.team')} search={options.length > MANY} disabled={!mayEdit} value={issue.teamId === null ? '' : String(issue.teamId)} options={options} onChange={(value) => change({ teamId: value === '' ? null : Number(value) })} />
    </Property>
  )
}

export function WatcherRow({ data, back, act }: { data: IssueProps['data']; back: string; act: ReturnType<typeof useAct>['act'] }) {
  const t = useText()
  const { detail, people } = data
  const values = detail.watchers.map((person) => person.id)
  const names = new Map([...detail.watchers, ...people].map((person) => [person.id, person.name || t('prj.deletedUser')]))
  const set = async (next: string[], before: string[]) => {
    const changed = [...next.filter((id) => !before.includes(id)), ...before.filter((id) => !next.includes(id))]
    for (const person of changed) await act('put', put(`/issues/${detail.issue.id}/watch`), { person, watching: next.includes(person), back })
  }
  return (
    <Property label={t('prj.field.watchers')}>
      <Several label={t('prj.field.watchers')} disabled={!detail.mayEdit} values={values.slice(0, 100)} options={[...names].slice(0, 500).map(([value, label]) => ({ value, label }))} onChange={set} />
    </Property>
  )
}

export function Tracked({ detail }: { detail: IssueProps['data']['detail'] }) {
  const t = useText()
  const { timeSpent, remainingEstimate, originalEstimate } = detail
  const whole = Math.max(timeSpent + (remainingEstimate ?? 0), originalEstimate ?? 0)
  const words = whole > timeSpent ? t('prj.worklog.of', { spent: minutesText(timeSpent), whole: minutesText(whole) }) : minutesText(timeSpent)
  return (
    <Property label={t('prj.field.tracked')}>
      <Stack gap={1}>
        <Text>{words}</Text>
        {whole > timeSpent ? <ProgressBar value={timeSpent / whole} label={words} /> : null}
      </Stack>
    </Property>
  )
}
