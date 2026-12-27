import { Button, Dialog, List, ListItem, Row, Select, Stack, Text, TextField, useEffect, useState, useT } from '@a-cloud/ui'
import { useAsk, type Act } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import type { Party } from '../shared/types.ts'
import { PeoplePicker, same } from './PeoplePicker.tsx'

type Door = { is_open: boolean; may_open: boolean; space: string | null; pages: string[] }

const keyOf = (party: Party): string => `${party.kind}:${party.id}`
const ROLES = ['view', 'comment', 'edit']

export function Share({ page, me, chosen, act, onClose }: { page: number; me: string; chosen: Party[]; act: Act; onClose: () => void }) {
  const t = useT()
  const [people, setPeople] = useState(chosen)
  const [words, setWords] = useState('')
  const [failed, setFailed] = useState(false)
  const { ask } = useAsk()
  const [doors, setDoors] = useState<Record<string, Door | null>>({})
  const [role, setRole] = useState('view')
  const closedOf = (kind: string) =>
    people.flatMap((one) => {
      const door = doors[keyOf(one)]
      return one.kind === kind && door && !door.is_open ? [door] : []
    })
  const look = async (party: Party) => {
    const door = await ask<Door | null>(`/pages/${page}/share/${party.kind === 'group' ? 'groups/' : ''}${encodeURIComponent(party.id)}`, null)
    setDoors((all) => ({ ...all, [keyOf(party)]: door }))
  }
  const add = (party: Party) => {
    setPeople([...people, party])
    void look(party)
  }
  useEffect(() => chosen.forEach((party) => void look(party)), [])
  const closed = closedOf('user')
  const isStuck = closed.some((door) => !door.may_open)
  const mayOpen = [...closed, ...closedOf('group')].filter((door) => door.may_open)
  const roles = [...(closed.length === 0 ? ['none'] : []), ...(mayOpen.some((door) => door.space !== null) ? ROLES : ['view'])]
  const chosenRole = roles.includes(role) ? role : 'view'
  const opened = chosenRole === 'none' ? [] : mayOpen
  const spaces = opened.flatMap((door) => (door.space === null ? [] : [door.space]))
  const pages = opened.flatMap((door) => door.pages)
  const told = [...[...new Set(spaces)].map((title) => fill(t('share.opens.space'), { title })), ...[...new Set(pages)].map((title) => fill(t('share.opens.page'), { title })), ...(isStuck ? [t('share.stuck')] : [])]
  const idsOf = (kind: string) => people.filter((one) => one.kind === kind).map((one) => one.id)
  const send = async () => {
    const done = await act.run('post', `/pages/${page}/share`, { people: idsOf('user'), groups: idsOf('group'), words, ...(opened.length === 0 ? {} : { role: chosenRole }) }, t('share.done'))
    if (done) onClose()
    else setFailed(true)
  }
  return (
    <Dialog title={t('share.title')} description={t('share.body')} open onClose={onClose}>
      <Stack gap={3}>
        <PeoplePicker label={t('share.people')} without={[{ kind: 'user', id: me, name: '' }, ...people]} onPick={add} />
        {people.length === 0 ? null : (
          <List label={t('share.people')}>
            {people.map((one) => (
              <ListItem
                key={keyOf(one)}
                title={one.name}
                description={one.kind === 'group' ? t('share.group') : doors[keyOf(one)]?.is_open === false ? t('share.closed') : undefined}
                leading={[{ kind: 'avatar', name: one.name }]}
                actions={[{ id: 'remove', icon: 'close', label: fill(t('people.remove'), { name: one.name }) }]}
                onAction={() => setPeople(people.filter((other) => !same(other, one)))}
              />
            ))}
          </List>
        )}
        {told.map((line) => (
          <Text key={line} size="small">
            {line}
          </Text>
        ))}
        {mayOpen.length > 0 && roles.length > 1 ? <Select label={t('share.role')} value={chosenRole} onChange={setRole} options={roles.map((value) => ({ value, label: t(value === 'none' ? 'share.none' : `role.${value}`) }))} /> : null}
        <TextField label={t('share.words')} multiline maxLength={300} value={words} onChange={setWords} />
        {failed && act.message !== '' ? <Text tone="danger">{act.message}</Text> : null}
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button variant="filled" onPress={() => void send()} disabled={act.busy || people.length === 0 || people.some((one) => doors[keyOf(one)] === undefined) || isStuck}>
            {t(opened.length === 0 ? 'share.send' : 'share.open')}
          </Button>
        </Row>
      </Stack>
    </Dialog>
  )
}
