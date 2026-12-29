import { Access, Callout, Dialog, Stack, Text, useCall, useEffect, useFormat, useFound, useState, useT } from '@a-cloud/ui'
import { get, post, remove, type AlbumRow } from '../generated.ts'
import { partiesOf, sharesOf, type Shared } from '../sharing.ts'

export function Sharing({ album, onClose }: { album: AlbumRow; onClose: () => void }) {
  const t = useT()
  const { fill } = useFormat()
  const call = useCall()
  const [shares, setShares] = useState<Shared[]>([])
  const [isBusy, setBusy] = useState(true)
  const [isRefused, setRefused] = useState(false)
  const { found, onSearch } = useFound(async (query: string) => {
    const { data } = await call('get', `${get('/parties')}?q=${encodeURIComponent(query)}`)
    return { query, people: partiesOf(data) }
  })
  const load = async () => {
    const { data } = await call('get', get(`/albums/${album.id}/shares`))
    setShares(sharesOf(data))
    setBusy(false)
  }
  useEffect(() => void load(), [])

  const change = async (asked: () => ReturnType<typeof call>) => {
    setBusy(true)
    const { errors } = await asked()
    setRefused(Object.keys(errors ?? {}).length > 0)
    await load()
  }
  const give = ({ id, role = 'view' }: { id: string; role?: string }) => void change(() => call('post', post(`/albums/${album.id}/shares`), { party: id, role }))
  const take = (id: string) => {
    const share = shares.find(({ party }) => party === id)
    if (share) void change(() => call('delete', remove(`/albums/${album.id}/shares/${share.id}`)))
  }
  const entries = shares.map(({ party, name, group, role }) => ({ id: party, title: name || t('everyone'), role, ...(group ? { group } : {}) }))
  return (
    <Dialog title={fill('album.sharing', { name: album.name })} open onClose={onClose}>
      <Stack gap={3}>
        {isRefused ? <Callout tone="danger">{t('failed')}</Callout> : null}
        <Access
          roles={[
            { value: 'view', label: t('role.view') },
            { value: 'edit', label: t('role.edit') },
          ]}
          owner={{ id: 'owner', title: album.owner }}
          entries={entries}
          found={found}
          disabled={isBusy}
          onSearch={onSearch}
          onAdd={give}
          onRole={give}
          onRemove={take}
        />
        <Text tone="muted" size="small">{t('album.shareHint')}</Text>
      </Stack>
    </Dialog>
  )
}
