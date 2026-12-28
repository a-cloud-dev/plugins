import { Button, Dialog, PeopleField, Row, Select, Stack, Text, TextField, useEffect, useState, useT, type Person } from '@a-cloud/ui'
import { useAsk, type Act } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import type { Party } from '../shared/types.ts'
import { chipOf, keyOf, partyOf, useParties, whoOf } from './parties.ts'

type Door = { is_open: boolean; may_open: boolean; is_closed_above: boolean; space: string | null; pages: string[] }
type Guest = Party & { door: Door | null }

const ROLES = ['view', 'comment', 'edit']
const NOBODY_IN = 'none'
const GROUP = 'group'

const whom = (guests: { name: string }[]): string => guests.map((one) => one.name).join(', ')
const only = (texts: (string | null)[]): string[] => [...new Set(texts.flatMap((text) => (text === null ? [] : [text])))]

function useDoors(page: number, chosen: Person[]) {
  const { ask } = useAsk()
  const [doors, setDoors] = useState<Record<string, Door | null>>({})
  const look = async (key: string) => {
    const { kind, id } = partyOf({ id: key })
    const door = await ask<Door | null>(`/pages/${page}/share/${kind === GROUP ? 'groups/' : ''}${encodeURIComponent(id)}`, null)
    setDoors((all) => ({ ...all, [key]: door }))
  }
  useEffect(() => chosen.filter((one) => !one.typed && !(one.id in doors)).forEach((one) => void look(one.id)), [chosen])
  const isReady = chosen.every((one) => !one.typed && one.id in doors)
  const guests: Guest[] = chosen.filter((one) => !one.typed).map((one) => ({ ...partyOf(one), door: doors[one.id] ?? null }))
  return { guests, isReady }
}

function plan(guests: Guest[], wanted: string) {
  const closed = guests.flatMap(({ kind, name, door }) => (door && !door.is_open ? [{ ...door, kind, name }] : []))
  const people = closed.filter((one) => one.kind === 'user')
  const mayOpen = closed.filter((one) => one.may_open)
  const intoSpace = mayOpen.some((one) => one.space !== null)
  const roles = [...(people.length === 0 ? [NOBODY_IN] : []), ...(intoSpace ? ROLES : ['view'])]
  const role = roles.includes(wanted) ? wanted : 'view'
  const opened = role === NOBODY_IN ? [] : mayOpen
  return { stuck: closed.filter((one) => !one.may_open), isStuck: people.some((one) => !one.may_open), roles: mayOpen.length > 0 && roles.length > 1 ? roles : [], role, mayOpen, opened, intoSpace }
}

export function Share({ page, me, chosen, act, onClose }: { page: number; me: string; chosen: Party[]; act: Act; onClose: () => void }) {
  const t = useT()
  const group = t('people.group')
  const [people, setPeople] = useState<Person[]>(chosen.map((party) => chipOf(whoOf(party), group)))
  const [words, setWords] = useState('')
  const [wanted, setWanted] = useState('view')
  const [failed, setFailed] = useState(false)
  const search = useParties((who) => chipOf(who, group), { without: [keyOf({ kind: 'user', id: me })] })
  const { guests, isReady } = useDoors(page, people)
  const { stuck, isStuck, roles, role, mayOpen, opened } = plan(guests, wanted)
  const told = [
    ...only(mayOpen.map((one) => one.space)).map((title) => fill(t('share.closed.space'), { title, name: whom(mayOpen.filter((one) => one.space === title)) })),
    ...only(mayOpen.flatMap((one) => one.pages)).map((title) => fill(t('share.closed.page'), { title, name: whom(mayOpen.filter((one) => one.pages.includes(title))) })),
    ...(guests.some((one) => one.kind === GROUP && (one.door === null || one.door.is_open)) ? [t('share.group')] : []),
    ...stuck.map(({ name, kind }) => fill(t(kind === GROUP ? 'share.stuck.group' : 'share.stuck'), { name })),
    ...(stuck.some((one) => one.is_closed_above) ? [t('share.stuck.above')] : []),
  ]
  const wordOf = (value: string) => t(value === NOBODY_IN ? 'share.none' : `role.${value}`)
  const idsOf = (kind: string) => guests.filter((one) => one.kind === kind).map((one) => one.id)
  const send = async () => {
    const done = await act.run('post', `/pages/${page}/share`, { people: idsOf('user'), groups: idsOf(GROUP), words, ...(opened.length === 0 ? {} : { role }) }, t('share.done'))
    if (done) onClose()
    else setFailed(true)
  }
  return (
    <Dialog title={t('share.title')} description={t('share.body')} open onClose={onClose}>
      <Stack gap={3}>
        <PeopleField label={t('share.people')} value={people} suggestedOnly autoFocus {...(search.found ? { found: search.found } : {})} {...(search.failed ? { error: t('load.failed') } : {})} onSearch={search.onSearch} onChange={setPeople} />
        {told.map((line) => (
          <Text key={line} size="small">
            {line}
          </Text>
        ))}
        {roles.length > 0 ? <Select label={t('share.let')} value={role} onChange={setWanted} options={roles.map((value) => ({ value, label: wordOf(value) }))} /> : null}
        <TextField label={t('share.words')} multiline maxLength={300} value={words} onChange={setWords} />
        {failed && act.message !== '' ? <Text tone="danger">{act.message}</Text> : null}
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button variant="filled" onPress={() => void send()} disabled={act.busy || people.length === 0 || !isReady || isStuck}>
            {t(opened.length === 0 ? 'share.send' : 'share.open')}
          </Button>
        </Row>
      </Stack>
    </Dialog>
  )
}
