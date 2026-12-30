import { Dialog, FilePicker, NavAction, NavItem, NavSection, useState, useT, useVisit } from '@a-cloud/ui'
import { post, remove, type AlbumRow, type Lens, type Place } from '../generated.ts'

type Props = { lens: Lens | 'people'; faces: boolean; canAdd: boolean; sources: readonly Place[]; albums: readonly AlbumRow[]; album: AlbumRow | null; picking: boolean; onPick: (on: boolean) => void; onRemoved: () => void }

const VIEWS = [
  { lens: 'all', to: '/', icon: 'picture' },
  { lens: 'favourites', to: '/favourites', icon: 'star' },
  { lens: 'memories', to: '/memories', icon: 'clock' },
  { lens: 'archive', to: '/archive', icon: 'archive' },
] as const

export function Side({ lens, faces, canAdd, sources, albums, album, picking, onPick, onRemoved }: Props) {
  const t = useT()
  const visit = useVisit()
  const [picked, setPicked] = useState(0)
  const add = (id: string) => {
    onPick(false)
    setPicked(picked + 1)
    void visit('post', post('/folders'), { folder: id })
  }
  const [leaving, setLeaving] = useState<Place | null>(null)
  const leave = async (id: number) => {
    setLeaving(null)
    await visit('delete', remove(`/folders/${id}`))
    onRemoved()
  }
  return (
    <>
      {canAdd ? <NavAction label={t('folder.add')} icon="plus" onPress={() => onPick(true)} /> : null}
      <NavSection>
        {VIEWS.map(({ lens: name, to, icon }) => (
          <NavItem key={name} label={t(name)} icon={icon} to={to} active={lens === name} />
        ))}
        {faces ? <NavItem label={t('people')} icon="user" to="/people" active={lens === 'people' || lens === 'person'} /> : null}
      </NavSection>
      {albums.length > 0 ? (
        <NavSection title={t('albums')}>
          {albums.map(({ id, name }) => (
            <NavItem key={String(id)} label={name} icon="picture" to={`/albums/${id}`} active={album?.id === id} />
          ))}
        </NavSection>
      ) : null}
      {sources.length > 0 ? (
        <NavSection title={t('folders')}>
          {sources.map(({ id, name }) => (
            <NavItem key={String(id)} label={name} icon="folder" menu={[{ id: 'remove', label: t('folder.remove'), icon: 'close' }]} onPress={() => setLeaving({ id, name, walked: true })} onChoose={() => setLeaving({ id, name, walked: true })} />
          ))}
        </NavSection>
      ) : null}
      <Dialog
        title={leaving?.name ?? ''}
        description={t('folder.leave')}
        open={leaving !== null}
        confirm={{ label: t('folder.remove') }}
        onConfirm={() => void (leaving && leave(Number(leaving.id)))}
        onClose={() => setLeaving(null)}
      />
      <FilePicker key={picked} label={t('folder.add')} kind="folder" write="needed" open={picking} onClose={() => onPick(false)} onChoose={({ id }) => add(String(id))} />
    </>
  )
}
