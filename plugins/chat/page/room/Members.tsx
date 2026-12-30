import { Button, List, ListItem, SearchField, Stack, Switch, Text, useEffect, useRef, useState, useT, type Mark } from '@a-cloud/ui'
import { post, type MemberView, type Talk } from '../generated.ts'
import { newKey, talkTo, type Act, type Outcome } from '../shared/act.ts'
import { PeoplePicker, type Chosen } from '../shared/PeoplePicker.tsx'
import { presenceText, SIGNAL_OF, statusText } from '../shared/status.ts'

type Props = { data: Talk; me: string; act: Act }

const marksOf = (member: MemberView, t: (key: string) => string): Mark[] => [
  ...(member.membership === 'invite' ? [{ kind: 'tag' as const, label: t('member.invited') }] : []),
  ...(member.role === 'member' ? [] : [{ kind: 'tag' as const, label: t(`role.${member.role}`), signal: 'blue' as const }]),
  ...(presenceText(member.status, t) === '' ? [] : [{ kind: 'chip' as const, label: presenceText(member.status, t), signal: SIGNAL_OF[member.status.presence] }]),
]

const MANY = 12
const WAIT_MS = 200

function useFound({ room, head, find }: Talk, act: Act) {
  const [typed, setTyped] = useState(find ?? '')
  const [found, setFound] = useState<MemberView[] | null>(null)
  const latest = useRef('')
  latest.current = typed.trim()
  useEffect(() => setTyped(find ?? ''), [find])
  useEffect(() => {
    const name = typed.trim()
    if (name === '') return setFound(null)
    const timer = setTimeout(() => {
      void act.ask<MemberView[]>(post(`/c/${room.id}/find-members`), { name }).then(({ ok, value, reason }) => {
        if (name !== latest.current) return
        if (ok) setFound(value ?? [])
        else act.say(reason)
      })
    }, WAIT_MS)
    return () => clearTimeout(timer)
  }, [typed, room.id, head])
  return { typed, setTyped, found: typed.trim() === '' ? null : found }
}

export function Members({ data, me, act }: Props) {
  const { room, head } = data
  const t = useT()
  const { typed, setTyped, found } = useFound(data, act)
  const [people, setPeople] = useState<Chosen[]>([])
  const [past, setPast] = useState(false)
  const at = `/c/${room.id}` as const
  const shown = head.members.filter((member) => member.membership === 'join' || member.membership === 'invite')
  const other = room.kind === 'direct' ? shown.find((member) => member.person !== me && member.person !== '') : undefined
  const choose = (member: MemberView, id: string) => {
    if (id === 'talk') void talkTo(act, member.person)
    else if (id === 'expel') void act.run(post(`${at}/expel`), { person: member.person }, t('member.removed'))
    else void act.run(post(`${at}/role`), { person: member.person, role: member.role === 'member' ? 'moderator' : 'member' })
  }
  const actionsOf = (member: MemberView) => [
    { id: 'talk', icon: 'comment' as const, label: t('member.talk') },
    ...(head.can_manage && member.role !== 'admin' ? [{ id: 'role', icon: 'star' as const, label: t(member.role === 'member' ? 'member.raise' : 'member.lower') }, { id: 'expel', icon: 'close' as const, label: t('member.remove'), danger: true }] : []),
  ]
  const invite = async () => {
    if (room.kind === 'direct') {
      const { ok, value, reason } = await act.ask<Outcome>(post('/talk'), { people: [...shown.map((member) => member.person).filter((person) => person !== me && person !== ''), ...people.map((person) => person.id)], key: newKey() })
      if (!ok) return act.say(reason)
      if (value?.go) act.go(value.go)
      return
    }
    if (await act.run(post(`${at}/invite`), { people: people.map((person) => person.id), past }, t('member.asked'))) setPeople([])
  }
  return (
    <Stack gap={3}>
      {head.can_invite ? (
        <Stack gap={2}>
          <PeoplePicker label={t('member.add')} chosen={people} onChange={setPeople} without={shown.map((member) => member.person)} act={act} />
          {people.length > 0 && (room.kind === 'group' || room.kind === 'meeting') ? <Switch label={t('member.past')} checked={past} onChange={setPast} /> : null}
          {people.length > 0 ? <Button variant="filled" onPress={() => void invite()}>{t(room.kind === 'direct' ? 'people.group' : 'member.invite')}</Button> : null}
        </Stack>
      ) : null}
      {other && (head.lookout || other.status.presence !== 'available') ? (
        <Switch label={t('member.lookout').replace('{name}', other.name)} checked={head.lookout} onChange={(on) => void act.run(post(`${at}/lookout`), { on })} />
      ) : null}
      {head.people > MANY || typed !== '' ? <SearchField label={t('member.find')} placeholder={t('member.find')} value={typed} onChange={setTyped} wide /> : null}
      {found === null && head.members.length < head.people ? <Text tone="muted">{t('panel.membersPart').replace('{some}', String(head.members.length)).replace('{all}', String(head.people))}</Text> : null}
      <List label={t('panel.members')} empty={t('member.nobody')}>
        {(found ?? shown).map((member) => (
          <ListItem
            key={member.person || member.name}
            title={member.person === me ? `${member.name} (${t('you')})` : member.name}
            description={statusText(member.status) || undefined}
            leading={[{ kind: 'avatar', name: member.name }]}
            trailing={marksOf(room.kind === 'direct' ? { ...member, role: 'member' } : member, t)}
            actions={member.person === me || member.person === '' ? undefined : actionsOf(member)}
            onAction={(id) => choose(member, id)}
          />
        ))}
      </List>
    </Stack>
  )
}
