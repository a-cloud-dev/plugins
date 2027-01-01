import { Callout, Dialog, List, ListItem, Stack, TextField, useCall, useFormat, useState, useT, useVisit } from '@a-cloud/ui'
import type { Tell } from '../acting.ts'
import { post, type AlbumRow } from '../generated.ts'

type Props = { ids: number[]; albums: readonly AlbumRow[]; tell: Tell; onDone: () => void; onClose: () => void }

export function Gather({ ids, albums, tell, onDone, onClose }: Props) {
  const t = useT()
  const { many, fill } = useFormat()
  const call = useCall()
  const visit = useVisit()
  const [name, setName] = useState('')
  const [isRefused, setRefused] = useState(false)

  const add = async ({ id, name: album }: AlbumRow) => {
    const { errors } = await call('post', post(`/albums/${id}/pictures`), { ids })
    if (Object.keys(errors ?? {}).length > 0) return setRefused(true)
    onDone()
    onClose()
    tell(fill('album.added', { name: album }))
  }
  const make = async () => {
    onDone()
    onClose()
    await visit('post', post('/albums'), { name, ids })
  }
  return (
    <Dialog title={many('album.gather', ids.length)} open confirm={{ label: t('album.make'), disabled: name.trim() === '' }} onConfirm={() => void make()} onClose={onClose}>
      <Stack gap={3}>
        {isRefused ? <Callout tone="danger">{t('album.full')}</Callout> : null}
        {albums.length > 0 ? (
          <List label={t('albums')}>
            {albums.map((album) => (
              <ListItem key={String(album.id)} title={album.name} leading={[{ kind: 'icon', icon: 'picture', label: t('album') }]} onPress={() => void add(album)} />
            ))}
          </List>
        ) : null}
        <TextField label={t('album.new')} value={name} maxLength={100} onChange={setName} />
      </Stack>
    </Dialog>
  )
}
