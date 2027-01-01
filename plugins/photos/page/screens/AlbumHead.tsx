import { Button, Dialog, Menu, Text, TextField, useFormat, useState, useT, useVisit } from '@a-cloud/ui'
import type { Tell } from '../acting.ts'
import { post, put, remove, type AlbumRow } from '../generated.ts'
import { Sharing } from './Sharing.tsx'
import { Storing } from './Storing.tsx'

type Open = 'share' | 'rename' | 'delete' | 'leave' | 'store' | null
type Props = { album: AlbumRow; tell: Tell }

export function AlbumHead({ album, tell }: Props) {
  const t = useT()
  const { fill } = useFormat()
  const visit = useVisit()
  const [open, setOpen] = useState<Open>(null)
  const [name, setName] = useState(album.name)
  const close = () => setOpen(null)
  const rename = async () => {
    close()
    const { errors } = (await visit('put', put(`/albums/${album.id}`), { name })) ?? {}
    if (Object.keys(errors ?? {}).length > 0) tell(t('failed'))
  }
  const items = [
    { id: 'store', label: t('album.store'), icon: 'folder' } as const,
    ...(album.editable ? [{ id: 'rename', label: t('album.rename'), icon: 'edit' } as const] : []),
    ...(album.mine ? [{ id: 'delete', label: t('album.delete'), icon: 'trash', danger: true } as const] : [{ id: 'leave', label: t('album.leave'), icon: 'close' } as const]),
  ]
  const isOpen = (id: string): id is 'rename' | 'delete' | 'leave' | 'store' => items.some((item) => item.id === id)
  return (
    <>
      {album.mine ? <Button variant="outlined" onPress={() => setOpen('share')}>{t('album.share')}</Button> : <Text tone="muted">{fill('album.from', { name: album.owner })}</Text>}
      <Menu label={t('more')} icon="more" items={items} onChoose={(id) => (isOpen(id) ? setOpen(id) : undefined)} />
      {open === 'store' ? <Storing album={Number(album.id)} name={album.name} tell={tell} onClose={close} /> : null}
      {open === 'share' ? <Sharing album={album} onClose={close} /> : null}
      {open === 'rename' ? (
        <Dialog title={t('album.rename')} open confirm={{ label: t('save'), disabled: name.trim() === '' }} onConfirm={() => void rename()} onClose={close}>
          <TextField label={t('album.name')} value={name} maxLength={100} autoFocus onChange={setName} />
        </Dialog>
      ) : null}
      {open === 'delete' ? <Dialog title={album.name} description={t('album.deleting')} open confirm={{ label: t('album.delete'), danger: true }} onConfirm={() => void visit('delete', remove(`/albums/${album.id}`))} onClose={close} /> : null}
      {open === 'leave' ? <Dialog title={album.name} description={t('album.leaving')} open confirm={{ label: t('album.leave') }} onConfirm={() => void visit('post', post(`/albums/${album.id}/leave`))} onClose={close} /> : null}
    </>
  )
}
