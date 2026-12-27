import { Access, Callout, Dialog, Stack, Text, useEffect, useState } from '@a-cloud/ui'
import { useOneCall, useRefusal } from './act.ts'
import { get, post, remove } from './generated.ts'
import { useText } from './model.ts'
import { granteeOf, keyOf, MOST_SHOWN, useParties } from './parties.ts'
import type { Share } from './types.ts'

type ShareWithProps = { kind: 'filter' | 'dashboard' | 'plan'; id: number; title: string; hint?: string; onClose: () => void }

const isShares = (value: unknown): value is Share[] => Array.isArray(value) && value.every((one) => typeof one?.id === 'number' && typeof one.name === 'string')

export function ShareWith({ kind, id, title, hint, onClose }: ShareWithProps) {
  const t = useText()
  const call = useOneCall()
  const refusal = useRefusal()
  const [shares, setShares] = useState<Share[]>([])
  const [error, setError] = useState('')
  const path = `/shares/${kind}/${id}` as const
  const told = (errors: Record<string, string>) => setError(refusal(errors) ?? '')
  const { found, onSearch } = useParties(get(`${path}/candidates`), told)
  const follow = async (answer: ReturnType<typeof call>) => {
    const { data, errors } = await answer
    told(errors)
    if (isShares(data)) setShares(data)
  }
  useEffect(() => {
    void follow(call('get', get(path)))
  }, [kind, id])
  const drop = (key: string) => {
    const share = shares.find((one) => keyOf(one) === key)
    if (share) void follow(call('delete', remove(`${path}/${share.id}`)))
  }
  const nameOf = (share: Share) => (share.everyone ? t('prj.member.everyone') : share.name || t('prj.deletedUser'))
  return (
    <Dialog title={title} open onClose={onClose}>
      <Stack gap={3}>
        {hint === undefined ? null : <Text tone="muted">{hint}</Text>}
        {error === '' ? null : <Callout tone="danger">{error}</Callout>}
        <Access
          label={t('prj.filter.sharedWith')}
          entries={shares.slice(0, MOST_SHOWN).map((share) => ({ id: keyOf(share), title: nameOf(share), group: share.userId === null }))}
          total={shares.length}
          empty={t('prj.filter.notShared')}
          {...(found ? { found } : {})}
          onSearch={onSearch}
          onAdd={({ id: key }) => void follow(call('post', post(path), granteeOf(key)))}
          onRemove={drop}
        />
      </Stack>
    </Dialog>
  )
}
