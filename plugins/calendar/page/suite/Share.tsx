import { Button, Dialog, List, ListItem, PeopleField, Row, Select, Stack, Switch, Text, useEffect, useState, type ComponentProps } from '@a-cloud/ui'
import type { CalendarShare, Party, ShareRole } from '@/host/api'
import { findParties } from '@/app/data/people'
import { sharesApi } from '@/app/data/shares'
import type { CalendarInfo } from '@/app/engine/model'
import { useEnv } from '@/app/state/env'

type Props = { calendar: CalendarInfo; tell: (message: string) => void; onClose: () => void }

const ROLES: readonly ShareRole[] = ['busy', 'view', 'edit', 'manage']
const MOST_FOUND = 20
const keyOf = ({ kind, id }: { kind: string; id: string }) => `${kind}:${id}`
const roleOf = (value: string): ShareRole => ROLES.find((role) => role === value) ?? 'view'

function useShares(calendar: string, onFailure: () => void) {
  const [shares, setShares] = useState<CalendarShare[] | 'loading' | 'failed'>('loading')
  useEffect(() => {
    sharesApi.list(calendar).then(setShares, () => setShares('failed'))
  }, [calendar])
  const follow = (run: Promise<CalendarShare[]>) => void run.then(setShares, onFailure)
  return { state: shares, shares: typeof shares === 'string' ? [] : shares, follow }
}

function Holder({ share, onRole, onRemove }: { share: CalendarShare; onRole: (role: ShareRole) => void; onRemove: () => void }) {
  const { t } = useEnv()
  const isEveryone = share.kind === 'everyone'
  const name = isEveryone ? t('cal.share.everyone') : share.name
  const roles = ROLES.filter((role) => !isEveryone || role !== 'manage')
  return (
    <ListItem
      title={name.slice(0, 500)}
      description={t(`cal.share.role.${share.role}.hint`)}
      leading={[share.kind === 'user' ? { kind: 'avatar', name: name.slice(0, 100), size: 'small' } : { kind: 'icon', icon: 'people', label: name.slice(0, 100) }]}
      actions={[{ id: 'remove', icon: 'close', label: t('cal.share.remove') }]}
      onAction={onRemove}
      below={<Select compact label={t('cal.share.roleOf', { name }).slice(0, 500)} value={share.role} options={roles.map((role) => ({ value: role, label: t(`cal.share.role.${role}`) }))} onChange={(role) => onRole(roleOf(role))} />}
    />
  )
}

export function Share({ calendar, tell, onClose }: Props) {
  const { t } = useEnv()
  const { state, shares, follow } = useShares(calendar.id, () => tell(t('cal.share.failed')))
  const [role, setRole] = useState<ShareRole>('view')
  const [parties, setParties] = useState<readonly Party[]>([])
  const [found, setFound] = useState<ComponentProps<'PeopleField'>['found']>(undefined)
  const taken = new Set(shares.map(({ kind, party }) => keyOf({ kind, id: party })))
  const everyone = shares.find(({ kind }) => kind === 'everyone')
  const search = async (query: string) => {
    const hits = (await findParties(query).catch(() => [])).filter((party) => !taken.has(keyOf(party))).slice(0, MOST_FOUND)
    setParties(hits)
    setFound({ query, people: hits.map((party) => ({ id: keyOf(party), title: party.name })) })
  }
  const add = (chosen: ComponentProps<'PeopleField'>['value']) => {
    const party = parties.find((one) => chosen.some(({ id }) => id === keyOf(one)))
    if (party) follow(sharesApi.grant(calendar.id, party, role))
  }
  const withAll = (isOn: boolean) => {
    if (isOn) follow(sharesApi.grant(calendar.id, { id: '', kind: 'everyone' }, 'busy'))
    else if (everyone) follow(sharesApi.revoke(calendar.id, everyone.id))
  }
  return (
    <Dialog open title={t('cal.share.title', { name: calendar.name }).slice(0, 500)} onClose={onClose}>
      <Stack gap={3}>
        {state === 'loading' ? <List loading label={t('cal.loading')} /> : null}
        {state === 'failed' ? <Text tone="danger">{t('cal.share.failed')}</Text> : null}
        {typeof state === 'string' ? null : (
          <>
            <Row gap={2}>
              <PeopleField autoFocus label={t('cal.share.add')} value={[]} {...(found ? { found } : {})} onSearch={(query) => void search(query)} onChange={add} />
              <Select label={t('cal.share.role')} value={role} options={ROLES.map((one) => ({ value: one, label: t(`cal.share.role.${one}`) }))} onChange={(chosen) => setRole(roleOf(chosen))} />
            </Row>
            {shares.length > 0 ? (
              <List label={t('cal.share.title', { name: calendar.name }).slice(0, 500)}>
                {shares.map((share) => <Holder key={share.id} share={share} onRole={(next) => follow(sharesApi.grant(calendar.id, { id: share.party, kind: share.kind }, next))} onRemove={() => follow(sharesApi.revoke(calendar.id, share.id))} />)}
              </List>
            ) : null}
            <Switch label={t('cal.share.withAll')} checked={everyone !== undefined} onChange={withAll} />
            <Text tone="muted" size="small">{t('cal.share.withAll.hint')}</Text>
          </>
        )}
        <Row align="end">
          <Button variant="filled" onPress={onClose}>{t('cal.share.done')}</Button>
        </Row>
      </Stack>
    </Dialog>
  )
}
