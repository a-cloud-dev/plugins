import { DateField, PeopleField, Section, Stack, TextField, useAct, useFormat, useFound, useT, type Person } from '@a-cloud/ui'
import type { Candidate, Frame, Sitting } from '../shared/types.ts'

type Props = { frame: Frame; holders: Sitting[]; onChange: (holders: Sitting[], chosen: Candidate | undefined) => void; onDetail: (at: number, changes: Partial<Sitting>) => void }

const MOST = 20
const keyOf = (one: Sitting, at: number) => one.person ?? `typed ${at} ${one.name}`

export function Details({ holders, onDetail, all }: Pick<Props, 'holders' | 'onDetail'> & { all: boolean }) {
  const t = useT()
  const { fill } = useFormat()
  return holders.map((one, at) => (
    <Section key={keyOf(one, at)} title={fill('details.of', { name: one.name })} open={holders.length === 1}>
      <Stack gap={3} columns={2}>
        {all ? <TextField label={t('address')} value={one.address} maxLength={120} onChange={(address) => onDetail(at, { address })} /> : null}
        <TextField label={t('phone')} value={one.phone} maxLength={50} onChange={(phone) => onDetail(at, { phone })} />
        <TextField label={t('place')} value={one.place} maxLength={120} onChange={(place) => onDetail(at, { place })} />
        {all ? <DateField label={t('since')} value={one.since} onChange={(since) => onDetail(at, { since })} /> : null}
      </Stack>
    </Section>
  ))
}

export function Holders({ frame, holders, onChange, onDetail }: Props) {
  const t = useT()
  const act = useAct()
  const { found, onSearch } = useFound(async (query: string) => {
    const candidates = await act.ask<Candidate[]>('get', `/c/${frame.id}/people?q=${encodeURIComponent(query)}`)
    return candidates && { query, candidates }
  })
  const people = (found?.candidates ?? []).map((one) => ({ id: one.id, title: one.name, description: one.seat === null ? undefined : t('has.position') }))
  const change = (next: Person[]) => {
    const before = new Map(holders.map((one, at) => [keyOf(one, at), one]))
    const fresh = next.find((one) => !before.has(one.id))
    const chosen = found?.candidates.find((one) => one.id === fresh?.id)
    const made = (one: Person): Sitting => ({ person: one.typed ? null : one.id, name: one.title, address: '', phone: '', place: '', since: '' })
    onChange(next.map((one) => before.get(one.id) ?? made(one)), chosen)
  }
  return (
    <Stack gap={3}>
      <PeopleField
        label={t('holders')}
        hint={t('holders.hint')}
        value={holders.map((one, at) => ({ id: keyOf(one, at), title: one.name }))}
        most={MOST}
        found={found ? { query: found.query, people } : undefined}
        onSearch={onSearch}
        onChange={change}
      />
      <Details holders={holders} onDetail={onDetail} all />
    </Stack>
  )
}
