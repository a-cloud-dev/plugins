import { Access, Button, Dialog, Row, Select, Stack, Switch, Text, useEffect, useFound, useState } from '@a-cloud/ui'
import type { CalendarShare, ShareRole } from '@/host/api'
import { findParties } from '@/data/people'
import { sharesApi } from '@/data/shares'
import type { CalendarInfo } from '@/engine/model'
import { useEnv } from '@/state/env'

type Props = { calendar: CalendarInfo; tell: (message: string) => void; onClose: () => void }

const ROLES: readonly ShareRole[] = ['view', 'busy', 'edit', 'manage']
const MOST_FOUND = 20
const MOST_SHOWN = 200
const keyOf = (kind: string, id: string) => `${kind}:${id}`
const partyOf = (key: string): [CalendarShare['kind'], string] => [key.startsWith('group:') ? 'group' : 'user', key.slice(key.indexOf(':') + 1)]
const whoOf = (kind: string, id: string, name: string) => ({ id: keyOf(kind, id), title: name.slice(0, 500), ...(kind === 'group' ? { group: true } : {}) })
const roleOf = (value: string | undefined): ShareRole => ROLES.find((role) => role === value) ?? 'view'

function useShares(calendar: string, onFailure: () => void) {
  const [shares, setShares] = useState<CalendarShare[] | 'loading' | 'failed'>('loading')
  useEffect(() => {
    sharesApi.list(calendar).then(setShares, () => setShares('failed'))
  }, [calendar])
  const follow = (run: Promise<CalendarShare[]>) => void run.then(setShares, onFailure)
  return { state: shares, shares: typeof shares === 'string' ? [] : shares, follow }
}

export function Share({ calendar, tell, onClose }: Props) {
  const { t, people } = useEnv()
  const failed = () => tell(t('cal.share.failed'))
  const { state, shares, follow } = useShares(calendar.id, failed)
  const { found, onSearch } = useFound(async (query: string) => {
    const parties = await findParties(query).catch(() => {
      failed()
      return []
    })
    return { query, people: parties.slice(0, MOST_FOUND).map(({ kind, id, name }) => whoOf(kind, id, name)) }
  })
  const [me] = people
  const roles = ROLES.map((role) => ({ value: role, label: t(`cal.share.role.${role}`), description: t(`cal.share.role.${role}.hint`) }))
  const everyone = shares.find(({ kind }) => kind === 'everyone')
  const named = shares.filter((share) => share !== everyone)
  const grant = ({ id, role }: { id: string; role?: string | undefined }) => {
    const [kind, party] = partyOf(id)
    follow(sharesApi.grant(calendar.id, { kind, id: party }, roleOf(role)))
  }
  const revoke = (id: string) => {
    const share = named.find(({ kind, party }) => keyOf(kind, party) === id)
    if (share) follow(sharesApi.revoke(calendar.id, share.id))
  }
  const withAll = (isOn: boolean) => {
    if (isOn) follow(sharesApi.grant(calendar.id, { id: '', kind: 'everyone' }, 'busy'))
    else if (everyone) follow(sharesApi.revoke(calendar.id, everyone.id))
  }
  return (
    <Dialog open title={t('cal.share.title', { name: calendar.name }).slice(0, 500)} onClose={onClose}>
      <Stack gap={4}>
        {state === 'failed' ? <Text tone="danger">{t('cal.share.failed')}</Text> : null}
        {state === 'failed' ? null : (
          <>
            <Access
              roles={roles}
              {...(calendar.owner === null && me ? { owner: { id: 'me', title: me.name.slice(0, 500) } } : {})}
              entries={named.slice(0, MOST_SHOWN).map(({ kind, party, name, role }) => ({ ...whoOf(kind, party, name), role }))}
              {...(state === 'loading' ? { empty: t('cal.loading') } : { total: named.length })}
              {...(found ? { found } : {})}
              onSearch={onSearch}
              onAdd={grant}
              onRole={grant}
              onRemove={revoke}
            />
            <Stack gap={1}>
              <Row gap={2} align="between">
                <Switch label={t('cal.share.withAll')} checked={everyone !== undefined} disabled={state === 'loading'} onChange={withAll} />
                {everyone ? <Select compact label={t('cal.share.roleOf', { name: t('cal.share.everyone') })} value={everyone.role} options={roles.filter(({ value }) => value !== 'manage').map(({ value, label }) => ({ value, label }))} onChange={(role) => follow(sharesApi.grant(calendar.id, { id: '', kind: 'everyone' }, roleOf(role)))} /> : null}
              </Row>
              <Text tone="muted" size="small">{t('cal.share.withAll.hint')}</Text>
            </Stack>
          </>
        )}
        <Row align="end">
          <Button variant="filled" onPress={onClose}>{t('cal.share.done')}</Button>
        </Row>
      </Stack>
    </Dialog>
  )
}
