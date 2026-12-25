import { Button, Dialog, Form, List, ListItem, Row, Select, Stack, Text, TextField, useEffect, useState, useT } from '@a-cloud/ui'
import { useAsk, type Act } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import type { Party } from '../shared/types.ts'
import { PeoplePicker } from './PeoplePicker.tsx'

type Door = { is_open: boolean; may_open: boolean; space: string | null; pages: string[] }

const ROLES = ['view', 'comment', 'edit']

export function Share({ page, me, chosen, act, onClose }: { page: number; me: string; chosen: Party[]; act: Act; onClose: () => void }) {
  const t = useT()
  const [people, setPeople] = useState(chosen)
  const [words, setWords] = useState('')
  const [failed, setFailed] = useState(false)
  const { ask } = useAsk()
  const [doors, setDoors] = useState<Record<string, Door | null>>({})
  const [role, setRole] = useState('view')
  const closed = people.flatMap((one) => {
    const door = doors[one.id]
    return door && !door.is_open ? [door] : []
  })
  const look = async (party: Party) => {
    const door = await ask<Door | null>(`/pages/${page}/share/${encodeURIComponent(party.id)}`, null)
    setDoors((all) => ({ ...all, [party.id]: door }))
  }
  const add = (party: Party) => {
    setPeople([...people, party])
    void look(party)
  }
  useEffect(() => chosen.forEach((party) => void look(party)), [])
  const isStuck = closed.some((door) => !door.may_open)
  const opened = closed.filter((door) => door.may_open)
  const spaces = opened.flatMap((door) => (door.space === null ? [] : [door.space]))
  const pages = opened.flatMap((door) => door.pages)
  const told = [...[...new Set(spaces)].map((title) => fill(t('share.opens.space'), { title })), ...[...new Set(pages)].map((title) => fill(t('share.opens.page'), { title })), ...(isStuck ? [t('share.stuck')] : [])]
  const send = async () => {
    const done = await act.run('post', `/pages/${page}/share`, { people: people.map((one) => one.id), words, ...(closed.length === 0 ? {} : { role }) }, t('share.done'))
    if (done) onClose()
    else setFailed(true)
  }
  return (
    <Dialog title={t('share.title')} description={t('share.body')} open onClose={onClose}>
      <Form onSubmit={() => void send()}>
        <Stack gap={3}>
          <PeoplePicker label={t('share.people')} persons without={[{ kind: 'user', id: me, name: '' }, ...people]} onPick={add} />
          {people.length === 0 ? null : (
            <List label={t('share.people')}>
              {people.map((one) => (
                <ListItem
                  key={one.id}
                  title={one.name}
                  description={doors[one.id]?.is_open === false ? t('share.closed') : undefined}
                  leading={[{ kind: 'avatar', name: one.name }]}
                  actions={[{ id: 'remove', icon: 'close', label: fill(t('people.remove'), { name: one.name }) }]}
                  onAction={() => setPeople(people.filter((other) => other.id !== one.id))}
                />
              ))}
            </List>
          )}
          {told.map((line) => (
            <Text key={line} size="small">
              {line}
            </Text>
          ))}
          {spaces.length > 0 ? <Select label={t('share.role')} value={role} onChange={setRole} options={ROLES.map((value) => ({ value, label: t(`role.${value}`) }))} /> : null}
          <TextField label={t('share.words')} multiline maxLength={300} value={words} onChange={setWords} />
          {failed && act.message !== '' ? <Text tone="danger">{act.message}</Text> : null}
          <Row align="end" gap={2}>
            <Button onPress={onClose}>{t('cancel')}</Button>
            <Button type="submit" variant="filled" disabled={act.busy || people.length === 0 || people.some((one) => doors[one.id] === undefined) || isStuck}>
              {t(closed.length === 0 ? 'share.send' : 'share.open')}
            </Button>
          </Row>
        </Stack>
      </Form>
    </Dialog>
  )
}
