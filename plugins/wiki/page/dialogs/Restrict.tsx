import { Access, Button, Dialog, Row, Select, Stack, Text, useEffect, useState, useT } from '@a-cloud/ui'
import { useAsk, type Act } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import { Loading } from '../shared/Frame.tsx'
import type { Party, Person } from '../shared/types.ts'
import { keyOf, partyOf, useParties, whoOf } from './parties.ts'
import { heldOf, namedOf, type Limit, type Named, type Restricted } from './restricted.ts'

type Held = { view: Party[]; edit: Party[]; inherited: { page: number; title: string | null; kind: string }[] }

const LIMITS: Limit[] = ['none', 'edit', 'view']
const MOST_SHOWN = 200

function Names({ value, owner, me, onChange }: { value: Restricted; owner: Person; me: string; onChange: (named: Named[]) => void }) {
  const t = useT()
  const search = useParties((who) => who, { without: [keyOf({ kind: 'user', id: owner.id })] })
  const { limit, named } = value
  const change = (id: string, role: string | undefined) => onChange(named.map((one) => (keyOf(one) === id ? { ...one, may: role === 'view' ? 'view' : 'edit' } : one)))
  const add = ({ id, role }: { id: string; role?: string | undefined }) => {
    const found = search.found?.people.find((one) => one.id === id)
    if (found) onChange([...named, { ...partyOf(found), may: limit === 'view' && role === 'view' ? 'view' : 'edit' }])
  }
  const roles = [
    { value: 'view', label: t('role.view') },
    { value: 'edit', label: t('role.edit') },
  ]
  return (
    <Stack gap={2}>
      {search.failed ? <Text tone="danger">{t('load.failed')}</Text> : null}
      <Access
        label={t(`restrict.${limit}`)}
        {...(limit === 'view' ? { roles } : {})}
        owner={{ id: keyOf({ kind: 'user', id: owner.id }), title: whoOf({ kind: 'user', ...owner }).title }}
        entries={named
          .filter((one) => one.id !== owner.id || one.kind !== 'user')
          .slice(0, MOST_SHOWN)
          .map((one) => ({ ...whoOf(one), ...(limit === 'view' ? { role: one.may } : {}) }))}
        {...(search.found ? { found: search.found } : {})}
        onSearch={search.onSearch}
        onAdd={add}
        onRole={({ id, role }) => change(id, role)}
        onRemove={(id) => onChange(named.filter((one) => keyOf(one) !== id))}
      />
      {owner.id === me ? null : <Text size="small" tone="muted">{t('restrict.you')}</Text>}
    </Stack>
  )
}

export function Restrict({ page, owner, me, act, onClose }: { page: number; owner: Person; me: string; act: Act; onClose: () => void }) {
  const t = useT()
  const { ask, failed } = useAsk()
  const [held, setHeld] = useState<Held | null>(null)
  const [value, setValue] = useState<Restricted>({ limit: 'none', named: [] })
  const [refused, setRefused] = useState(false)
  useEffect(() => {
    void ask<Held | null>(`/pages/${page}/restrictions`, null).then((found) => {
      setHeld(found)
      if (found) setValue(namedOf(found))
    })
  }, [page])
  const save = async () => {
    if (await act.run('put', `/pages/${page}/restrictions`, heldOf(value, { kind: 'user', id: me, name: '' }), t('restrict.done'))) onClose()
    else setRefused(true)
  }
  return (
    <Dialog title={t('restrict.title')} description={t('restrict.body')} open onClose={onClose}>
      {held ? (
        <Stack gap={4}>
          {held.inherited.map((from) => (
            <Text key={`${from.page}:${from.kind}`} tone="muted">
              {fill(t(`restrict.inherited.${from.kind}`), { title: from.title ?? t('restrict.hidden') })}
            </Text>
          ))}
          <Select label={t('restrict.who')} value={value.limit} onChange={(next) => setValue({ ...value, limit: LIMITS.find((one) => one === next) ?? 'none' })} options={LIMITS.map((limit) => ({ value: limit, label: t(`restrict.limit.${limit}`) }))} />
          {value.limit === 'none' ? null : <Names value={value} owner={owner} me={me} onChange={(named) => setValue({ ...value, named })} />}
          {refused && act.message !== '' ? <Text tone="danger">{act.message}</Text> : null}
          <Row align="end" gap={2}>
            <Button onPress={onClose}>{t('cancel')}</Button>
            <Button variant="filled" disabled={act.busy} onPress={() => void save()}>
              {t('save')}
            </Button>
          </Row>
        </Stack>
      ) : failed ? (
        <Text tone="danger">{t('load.failed')}</Text>
      ) : (
        <Loading />
      )}
    </Dialog>
  )
}
