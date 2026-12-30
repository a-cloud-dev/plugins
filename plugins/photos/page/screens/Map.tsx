import { AppHeader, Button, Empty, Page, Surface, Toast, useFormat, useState, useSurface, useT, useVisit, type Json } from '@a-cloud/ui'
import { useTold } from '../acting.ts'
import { get, post, type Map as Props } from '../generated.ts'
import { fieldsOf } from '../picture.ts'
import { useSearching } from '../searching.ts'
import { en } from '../texts/en.ts'
import { Side } from './Side.tsx'

const WORDS = Object.keys(en).filter((key) => key.startsWith('places.'))
const sidesOf = (data: Json): string => (Array.isArray(data) ? data.map(Number).join(',') : '')

export function frameOf(data: Json) {
  const { south, west, north, east, zoom } = fieldsOf(data)
  return { south: Number(south), west: Number(west), north: Number(north), east: Number(east), zoom: Number(zoom) }
}

export function Map({ frame = null, all = null, spots = [], towns = [], here = 0, unplaced = 0, sources = [], albums = [], faces = false, view = '' }: Partial<Props>) {
  const t = useT()
  const { many } = useFormat()
  const visit = useVisit()
  const canvas = useSurface()
  const { told, tell } = useTold()
  const searching = useSearching('')
  const [isPicking, setPicking] = useState(false)

  const acts: Readonly<Record<string, (data: Json) => void>> = {
    moved: (data) => void visit('post', post('/map'), { frame: frameOf(data), w: view }, { background: true }),
    open: (data) => void visit('get', get('/map/pictures'), { area: sidesOf(data) }),
  }
  const words = Object.fromEntries(WORDS.map((key) => [key.slice('places.'.length), t(key)]))
  const note = Number(unplaced) > 0 ? many('unplaced', Number(unplaced)) : ''
  const files = Object.fromEntries(spots.map(({ photo }) => [String(photo), String(photo)]))
  const data = { frame: frame ? { ...frame } : null, all: all ? { ...all } : null, spots: spots.map((spot) => ({ ...spot })), towns: towns.map((town) => ({ ...town })), here: Number(here), note, words }
  return (
    <Page title={t('map')} fill={all !== null} {...searching}>
      <AppHeader title={t('map')} />
      <Side lens="map" faces={faces} canAdd sources={sources} albums={albums} picking={isPicking} onPick={setPicking} tell={tell} />
      {all ? (
        <Surface name="map" label={t('map')} height="fill" autoFocus surface={canvas} files={files} data={data} onMessage={({ type, data }) => acts[type]?.(data)} />
      ) : (
        <Empty icon="navigation" title={t('map.none')} body={t('map.none.text')}>
          {sources.length === 0 ? <Button variant="filled" onPress={() => setPicking(true)}>{t('folder.add')}</Button> : null}
        </Empty>
      )}
      {told ? <Toast key={told.key} message={told.message} /> : null}
    </Page>
  )
}
