import { FilePicker, NavAction, NavItem, NavSection, useState, useT, useVisit } from '@a-cloud/ui'
import type { Tell } from '../acting.ts'
import { post, type AlbumRow, type Lens, type Place } from '../generated.ts'
import { Bring } from './Bring.tsx'

type Props = { lens: Lens | 'people' | 'duplicates' | 'map'; faces: boolean; canAdd: boolean; sources: readonly Place[]; albums: readonly AlbumRow[]; album?: AlbumRow | null; folder?: Place | null; picking: boolean; onPick: (on: boolean) => void; tell: Tell }

const VIEWS = [
  { lens: 'all', to: '/', icon: 'picture' },
  { lens: 'favourites', to: '/favourites', icon: 'star' },
  { lens: 'memories', to: '/memories', icon: 'clock' },
  { lens: 'archive', to: '/archive', icon: 'archive' },
] as const
const KINDS = '.jpg,.jpeg,.png,.webp,.gif,.avif,.heic,.heif,.hif,.mp4,.m4v,.mov'

export function Side({ lens, faces, canAdd, sources, albums, album = null, folder = null, picking, onPick, tell }: Props) {
  const t = useT()
  const visit = useVisit()
  const [picked, setPicked] = useState(0)
  const [brought, setBrought] = useState<string[]>([])
  const add = (id: string) => {
    onPick(false)
    setPicked(picked + 1)
    void visit('post', post('/folders'), { folder: id })
  }
  const items = [
    { id: 'bring', label: t('bring'), icon: 'upload', file: { accept: KINDS, multiple: true } },
    { id: 'folder', label: t('folder.add'), icon: 'folder' },
  ] as const
  return (
    <>
      {canAdd ? <NavAction label={t('add')} icon="plus" items={[...items]} onChoose={() => onPick(true)} onFile={({ files }) => setBrought(files.map(({ id }) => id))} /> : null}
      <NavSection>
        {VIEWS.map(({ lens: name, to, icon }) => (
          <NavItem key={name} label={t(name)} icon={icon} to={to} active={lens === name} />
        ))}
        {faces ? <NavItem label={t('people')} icon="user" to="/people" active={lens === 'people' || lens === 'person'} /> : null}
        {sources.length > 0 ? <NavItem label={t('map')} icon="navigation" to="/map" active={lens === 'map' || lens === 'area'} /> : null}
        {sources.length > 0 ? <NavItem label={t('duplicates')} icon="copy" to="/duplicates" active={lens === 'duplicates'} /> : null}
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
            <NavItem key={String(id)} label={name} icon="folder" to={`/folders/${id}`} active={folder?.id === id} />
          ))}
        </NavSection>
      ) : null}
      {brought.length > 0 ? <Bring files={brought} sources={sources} tell={tell} onClose={() => setBrought([])} /> : null}
      <FilePicker key={picked} label={t('folder.add')} kind="folder" write="needed" open={picking} onClose={() => onPick(false)} onChoose={({ id }) => add(String(id))} />
    </>
  )
}
