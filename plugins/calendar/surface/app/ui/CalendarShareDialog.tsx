import { useEffect, useState } from 'react'
import type { CalendarShare, Party, ShareRole } from '@/host/api'
import { AccessDialog } from '@/ui/AccessDialog'
import { Switch } from '@/ui/Fields'
import { notifyError } from '@/ui/hooks/snackbar'
import { findParties } from '../data/people'
import { sharesApi } from '../data/shares'
import type { CalendarInfo } from '../engine/model'
import { useEnv } from '../state/env'

const ROLES: readonly ShareRole[] = ['busy', 'view', 'edit', 'manage']
const PAUSE_MS = 200
const keyOf = (party: { kind: string; id: string }) => `${party.kind}:${party.id}`

function useShares(calendar: string, onFailure: () => void) {
  const [shares, setShares] = useState<CalendarShare[] | null>(null)
  const [failed, setFailed] = useState(false)
  useEffect(() => {
    sharesApi.list(calendar).then(setShares, () => setFailed(true))
  }, [calendar])
  const follow = (run: Promise<CalendarShare[]>) => run.then(setShares, onFailure)
  return { shares, failed, follow }
}

function useParties(query: string): Party[] | null {
  const [found, setFound] = useState<Party[] | null>(null)
  useEffect(() => {
    if (query.trim() === '') return setFound(null)
    const timer = setTimeout(() => void findParties(query).then(setFound, () => setFound([])), PAUSE_MS)
    return () => clearTimeout(timer)
  }, [query])
  return found
}

export function CalendarShareDialog({ calendar, onClose }: { calendar: CalendarInfo; onClose: () => void }) {
  const { t, locale } = useEnv()
  const [query, setQuery] = useState('')
  const [newRole, setNewRole] = useState<ShareRole>('view')
  const { shares, failed, follow } = useShares(calendar.id, () => notifyError(t('cal.share.failed')))
  const parties = useParties(query)
  const roleOf = (value: string) => ROLES.find((role) => role === value) ?? 'view'
  const add = (key: string) => {
    const party = parties?.find((candidate) => keyOf(candidate) === key)
    if (!party) return
    setQuery('')
    void follow(sharesApi.grant(calendar.id, party, newRole))
  }
  const changeRole = (key: string, role: string) => {
    const share = shares?.find((candidate) => candidate.id === key)
    if (share) void follow(sharesApi.grant(calendar.id, { id: share.party, kind: share.kind }, roleOf(role)))
  }
  const everyone = shares?.find((share) => share.kind === 'everyone')
  const shareWithAll = (next: boolean) => {
    if (next) void follow(sharesApi.grant(calendar.id, { id: '', kind: 'everyone' }, 'busy'))
    else if (everyone) void follow(sharesApi.revoke(calendar.id, everyone.id))
  }
  const roles = ROLES.map((role) => ({ value: role, label: t(`cal.share.role.${role}`), description: t(`cal.share.role.${role}.hint`) }))
  const taken = new Set(shares?.map((share) => `${share.kind}:${share.party}`))
  return (
    <AccessDialog
      title={t('cal.share.title', { name: calendar.name })}
      locale={locale}
      state={failed ? 'failed' : shares === null ? 'loading' : 'ready'}
      roles={roles}
      labels={{ add: t('cal.share.add'), role: t('cal.share.role'), roleOf: t('cal.share.roleOf'), done: t('cal.share.done'), remove: t('cal.share.remove'), noMatches: t('cal.share.noMatches'), loading: t('cal.loading'), failed: t('cal.share.failed') }}
      entries={(shares ?? []).map((share) => ({ key: share.id, name: share.kind === 'everyone' ? t('cal.share.everyone') : share.name, role: share.role, picture: share.kind === 'user' ? 'person' : 'group', ...(share.kind === 'everyone' ? { roles: roles.filter(({ value }) => value !== 'manage') } : {}) }))}
      query={query}
      matches={parties?.filter((party) => !taken.has(keyOf(party))).map((party) => ({ key: keyOf(party), name: party.name, picture: party.kind === 'group' ? 'group' : 'person' })) ?? null}
      newRole={newRole}
      onQuery={setQuery}
      onNewRole={(role) => setNewRole(roleOf(role))}
      onAdd={add}
      onRole={changeRole}
      onRemove={(key) => void follow(sharesApi.revoke(calendar.id, key))}
      onClose={onClose}
    >
      {shares === null ? null : (
        <div className="mt-3 flex items-center justify-between gap-4 border-t border-border pt-3 text-sm">
          <span className="min-w-0">
            <span className="block">{t('cal.share.withAll')}</span>
            <span className="block text-xs text-muted-foreground">{t('cal.share.withAll.hint')}</span>
          </span>
          <Switch label={t('cal.share.withAll')} checked={everyone !== undefined} onChange={shareWithAll} />
        </div>
      )}
    </AccessDialog>
  )
}
