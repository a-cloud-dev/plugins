import { useState } from 'react'
import type { MemberCandidates } from '@/types/api'
import { Avatar } from '@/ui/Avatar'
import { Button } from '@/ui/Button'
import { Select } from '@/ui/kit'
import { useLoadOnChange } from '@/ui/hooks/useLoadOnChange'
import { projectsApi } from '../data/projectsApi'
import { act, attempt } from '../model/act'
import { useScope } from '../state/context'
import { Block, ItemRow } from './SettingsParts'

const ROLES = ['admin', 'member', 'viewer'] as const

export function SettingsMembers() {
  const { t, project, config } = useScope()
  const [people, setPeople] = useState<MemberCandidates>({ people: [], groups: [] })
  const [pick, setPick] = useState({ person: '', role: 'member' })
  const { person, role } = pick
  useLoadOnChange(String(project.id), () => void attempt(() => projectsApi.candidates(project.id, '')).then((found) => setPeople(found ?? { people: [], groups: [] })))
  const roles = ROLES.map((r) => ({ value: r, label: t.by(`prj.role.${r}`), text: t.by(`prj.role.${r}`) }))
  return (
    <Block title={t('prj.settings.members')} hint={t('prj.settings.membersHint')}>
      {config.members.map((member) => (
        <ItemRow key={member.id} removeLabel={t('prj.member.remove')} onRemove={() => void act(() => projectsApi.removeMember(project.id, member.id))}>
          <Avatar name={member.name} id={member.userId ?? 0} size={28} />
          <span className="flex-1">{member.name}{member.groupId ? ` · ${t('prj.member.group')}` : ''}</span>
          <Select label={t('prj.member.role')} value={member.role} width={150} pill options={roles} onChange={(next) => void act(() => projectsApi.setMember(project.id, { userId: member.userId ?? undefined, groupId: member.groupId ?? undefined, role: next }))} />
        </ItemRow>
      ))}
      <div className="flex items-center gap-3 pt-2">
        <Select field label={t('prj.member.add')} value={person} width={260} options={[{ value: '', label: t('prj.member.choose'), text: t('prj.member.choose') }, ...people.groups.map((g) => ({ value: `g${g.id}`, label: `${g.name} · ${t('prj.member.group')}`, text: g.name })), ...people.people.map((p) => ({ value: `u${p.id}`, label: p.displayName, text: p.displayName }))]} onChange={(value) => setPick({ ...pick, person: value })} />
        <Select field label={t('prj.member.role')} value={role} width={150} options={roles} onChange={(value) => setPick({ ...pick, role: value })} />
        <Button variant="outlined" disabled={person === ''} onClick={() => void act(() => projectsApi.setMember(project.id, person.startsWith('g') ? { groupId: Number(person.slice(1)), role } : { userId: Number(person.slice(1)), role }).then(() => { setPick({ ...pick, person: '' }); return projectsApi.candidates(project.id, '') })).then((found) => setPeople(found ?? { people: [], groups: [] }))}>{t('prj.add')}</Button>
      </div>
    </Block>
  )
}
