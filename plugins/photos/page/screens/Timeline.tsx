import { AppHeader, Button, Empty, Page, Surface, Toast, useState, useSurface, useFormat, useLocale, useT } from '@a-cloud/ui'
import { useActs, useTold } from '../acting.ts'
import type { Timeline as Props } from '../generated.ts'
import { en } from '../texts/en.ts'
import { useSearching } from '../searching.ts'
import { AlbumHead } from './AlbumHead.tsx'
import { Details } from './Details.tsx'
import { FolderHead } from './FolderHead.tsx'
import { Gather } from './Gather.tsx'
import { PersonHead } from './PersonHead.tsx'
import { Side } from './Side.tsx'
import { State } from './State.tsx'

const NOTHING = { waiting: 0, odd: 0, looking: false }
const WORDS = Object.keys(en).filter((key) => key.startsWith('words.'))

type Sheet = Pick<Props, 'cells' | 'whole'>

const filesOf = ({ cells, whole }: Sheet): Record<string, string> =>
  Object.fromEntries([...cells.map(({ id }) => String(id)), ...whole.map((id) => `whole.${id}`)].map((name) => [name, name]))

export function Timeline({ lens = 'all', days = [], total = 0, more = false, start = 0, cells = [], whole = [], correctable = [], sources = [], work = NOTHING, albums = [], album = null, person = null, folder = null, query = '', around = null, others = [], faces = false, view = '' }: Partial<Props>) {
  const t = useT()
  const { fill } = useFormat()
  const isGerman = useLocale().startsWith('de')
  const canvas = useSurface()
  const searching = useSearching(lens === 'search' ? query : '')
  const [picking, setPicking] = useState(false)
  const { told, tell } = useTold()
  const { acts, picture, close, isOpened, gathered, gather } = useActs({ canvas, lens, album: album ? Number(album.id) : null, someone: person ? Number(person.id) : null, folder: folder ? Number(folder.id) : null, query, view, tell })

  const isEmpty = Number(total) === 0
  const isNew = sources.length === 0 && lens === 'all'
  const spot = (isGerman ? around?.german : around?.english)?.split(',')[0]
  const title = album?.name ?? (person ? person.name || t('person.unnamed') : folder?.name ?? (lens === 'search' ? query : lens === 'area' && spot ? fill('area.around', { place: spot }) : t(lens)))
  const words = Object.fromEntries(WORDS.map((key) => [key.slice('words.'.length), t(key)]))
  const data = { lens, editable: album?.editable ?? false, days: [...days], total, more, start, cells: cells.map((cell) => ({ ...cell })), whole: [...whole], correctable: [...correctable], words }
  return (
    <Page title={title} fill={!isEmpty} {...searching}>
      <AppHeader title={title} actions={album ? <AlbumHead key={String(album.id)} album={album} tell={tell} /> : person ? <PersonHead key={String(person.id)} person={person} others={others} tell={tell} /> : <>{folder ? <FolderHead key={String(folder.id)} folder={folder} tell={tell} /> : null}<State work={work} /></>} />
      <Side lens={lens} faces={faces} canAdd={!isOpened} sources={sources} albums={albums} album={album} folder={folder} picking={picking} onPick={setPicking} tell={tell} />
      {isEmpty ? (
        <Empty icon="picture" title={t(isNew ? 'empty.title' : lens === 'search' ? 'search.none' : lens)} body={t(isNew ? 'empty.text' : album && !album.mine ? 'empty.shared' : `empty.${lens}`)}>
          {isNew ? <Button variant="filled" onPress={() => setPicking(true)}>{t('folder.add')}</Button> : null}
        </Empty>
      ) : (
        <Surface key={`${lens}.${album?.id ?? person?.id ?? folder?.id ?? query}`} name="timeline" label={t('timeline.label')} height="fill" autoFocus surface={canvas} files={filesOf({ cells, whole })} data={data} onMessage={({ type, data }) => acts[type]?.(data)} />
      )}
      {picture ? <Details picture={picture} onClose={close} /> : null}
      {gathered.length > 0 ? <Gather ids={gathered} albums={albums.filter(({ editable }) => editable)} tell={tell} onDone={() => canvas.send('clear')} onClose={() => gather([])} /> : null}
      {told ? <Toast key={told.key} message={told.message} {...(told.undo ? { action: t('undo'), onAction: told.undo } : {})} /> : null}
    </Page>
  )
}
