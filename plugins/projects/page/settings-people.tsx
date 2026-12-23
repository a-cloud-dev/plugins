import { List, ListItem, Row, SearchField, Section, Select, Stack, Text, useCall, useState } from '@a-cloud/ui'
import { get, put, remove } from './generated.ts'
import { useText } from './model.ts'
import type { SettingsProps } from './settings.tsx'
import type { Candidates, Member } from './types.ts'

const ROLES = ['admin', 'member', 'viewer'] as const
const RIGHTS = ['comment', 'sprints', 'archive', 'remove'] as const
const NOBODY: Candidates = { people: [], groups: [] }

export function People({ project, config, send }: SettingsProps) {
  const t = useText()
  const call = useCall()
  const [words, setWords] = useState('')
  const [found, setFound] = useState(NOBODY)
  const [role, setRole] = useState('member')
  const roles = ROLES.map((id) => ({ value: id, label: t(`prj.role.${id}`) }))
  const path = `/${project.key}/members` as const
  const search = async (text: string) => {
    setWords(text)
    if (text.trim() === '') return setFound(NOBODY)
    const { data } = await call('get', get(`/${project.key}/candidates?q=${encodeURIComponent(text)}` as `/${string}/candidates`))
    setFound((data as Candidates | undefined) ?? NOBODY)
  }
  const add = async (grantee: { userId: string } | { groupId: string }) => {
    if (!(await send('put', put(path), { member: { ...grantee, role } }))) return
    setWords('')
    setFound(NOBODY)
  }
  const change = (member: Member, next: string) => void send('put', put(path), { member: { userId: member.userId, groupId: member.groupId, role: next } })
  const mark = (name: string, isGroup: boolean) => (isGroup ? ({ kind: 'icon', icon: 'people', label: t('prj.member.group') } as const) : ({ kind: 'avatar', name } as const))
  return (
    <Section title={t('prj.settings.members')} hint={t('prj.settings.membersHint')}>
      <Stack gap={4}>
        <Row gap={2}>
          <SearchField label={t('prj.member.add')} placeholder={t('prj.member.add')} value={words} onChange={(text) => void search(text)} />
          <Select compact label={t('prj.member.role')} value={role} options={roles} onChange={setRole} />
        </Row>
        {words.trim() === '' ? null : (
          <List label={t('prj.member.choose')} empty={t('prj.command.empty')}>
            {found.people.map((person) => <ListItem key={person.id} title={person.name} leading={[mark(person.name, false)]} onPress={() => void add({ userId: person.id })} />)}
            {found.groups.map((group) => <ListItem key={group.id} title={group.name} leading={[mark(group.name, true)]} onPress={() => void add({ groupId: group.id })} />)}
          </List>
        )}
        {config.members.map((member) => (
          <Row key={member.id} gap={3}>
            <List label={member.name}>
              <ListItem title={member.name} leading={[mark(member.name, member.groupId !== null)]} actions={[{ id: 'remove', icon: 'close', label: `${t('prj.member.remove')}: ${member.name}` }]} onAction={() => void send('delete', remove(`${path}/${member.id}`))} />
            </List>
            <Select compact label={`${t('prj.member.role')}: ${member.name}`} value={member.role} options={roles} onChange={(next) => change(member, next)} />
          </Row>
        ))}
        <Row gap={3} wrap>
          {RIGHTS.filter((right) => right !== 'sprints' || project.kind === 'scrum').map((right) => <Select key={right} label={t(`prj.right.${right}`)} value={String(project.rights[right])} options={roles.map(({ label }, index) => ({ value: String(3 - index), label: t('prj.right.from', { role: label }) })).slice(0, right === 'comment' ? 3 : 2)} onChange={(least) => void send('put', put(`/projects/${project.key}`), { project: { rights: { ...project.rights, [right]: Number(least) } } })} />)}
        </Row>
        {config.members.length === 0 ? <Text tone="muted">{t('prj.command.empty')}</Text> : null}
      </Stack>
    </Section>
  )
}
