import { Access, Callout, Properties, Property, Section, Select, Stack, useState } from '@a-cloud/ui'
import { useRefusal } from './act.ts'
import { get, put, remove } from './generated.ts'
import { useText } from './model.ts'
import { granteeOf, keyOf, MOST_SHOWN, useParties } from './parties.ts'
import type { SettingsProps } from './settings.tsx'
import { useSure } from './sure.tsx'
import type { Member } from './types.ts'

const ROLES = ['admin', 'member', 'viewer'] as const
const GIVEN = ['member', 'viewer', 'admin'] as const
const RIGHTS = ['comment', 'sprints', 'archive', 'remove'] as const

export function People({ project, config, send }: SettingsProps) {
  const t = useText()
  const refusal = useRefusal()
  const [error, setError] = useState('')
  const { ask, question } = useSure()
  const { found, onSearch } = useParties(get(`/${project.key}/candidates`), (errors) => setError(refusal(errors) ?? ''))
  const roles = GIVEN.map((id) => ({ value: id, label: t(`prj.role.${id}`), description: t(`prj.roleHint.${id}`) }))
  const path = `/${project.key}/members` as const
  const nameOf = (member: Member) => (member.everyone ? t('prj.member.everyone') : member.name || t('prj.deletedUser'))
  const withMember = (key: string, run: (member: Member) => void) => config.members.filter((member) => keyOf(member) === key).forEach(run)
  const leave = (member: Member) => ask({ title: `${t('prj.member.remove')}: ${nameOf(member)}`, body: t('prj.sure.member'), label: t('prj.member.remove'), run: () => void send('delete', remove(`${path}/${member.id}`)) })
  return (
    <Section title={t('prj.settings.members')}>
      <Stack gap={4}>
        {error === '' ? null : <Callout tone="danger">{error}</Callout>}
        <Access
          roles={roles}
          entries={config.members.slice(0, MOST_SHOWN).map((member) => ({ id: keyOf(member), title: nameOf(member), role: member.role, group: member.userId === null }))}
          total={config.members.length}
          {...(found ? { found } : {})}
          onSearch={onSearch}
          onAdd={({ id, role }) => void send('put', put(path), { member: { ...granteeOf(id), role: role ?? GIVEN[0] } })}
          onRole={({ id, role }) => withMember(id, (member) => void send('put', put(path), { member: { id: member.id, role } }))}
          onRemove={(id) => withMember(id, leave)}
        />
        {question}
      </Stack>
    </Section>
  )
}

export function Permissions({ project, send }: SettingsProps) {
  const t = useText()
  const least = ROLES.map((id, index) => ({ value: String(3 - index), label: t('prj.right.from', { role: t(`prj.role.${id}`) }) }))
  const set = (right: string, level: string) => void send('put', put(`/projects/${project.key}`), { project: { rights: { ...project.rights, [right]: Number(level) } } })
  return (
    <Section title={t('prj.settings.rights')}>
      <Properties label={t('prj.settings.rights')}>
        {RIGHTS.filter((right) => right !== 'sprints' || project.kind === 'scrum').map((right) => (
          <Property key={right} label={t(`prj.right.${right}`)}>
            <Select compact label={t(`prj.right.${right}`)} value={String(project.rights[right])} options={least.slice(0, right === 'comment' ? 3 : 2)} onChange={(level) => set(right, level)} />
          </Property>
        ))}
      </Properties>
    </Section>
  )
}
