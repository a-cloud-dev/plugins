import type { SurfaceArea } from '@a-cloud/ui/surface'
import '@a-cloud/ui/surface.css'
import { rowOf, type RowWords } from '../../../kit/shared/surface/row.ts'
import { drawingOf } from './core/drawings.ts'
import './gallery.css'

type Shown = { tiles: Tile[]; all: boolean; words: RowWords }
type Tile = { id: string; label: string; kind: string; picture: string | null }

const pictured = (address: string): HTMLImageElement => {
  const image = document.createElement('img')
  image.src = address
  image.alt = ''
  return image
}

const drawn = ({ label, kind, picture }: Tile, assets: string): HTMLButtonElement => {
  const button = document.createElement('button')
  button.type = 'button'
  button.className = `tile ${kind}`
  const page = document.createElement('span')
  page.className = picture ? 'page' : 'page blank'
  const kindly = pictured(drawingOf(kind, assets))
  kindly.className = 'kind'
  page.append(picture ? pictured(new URL(`${picture}.webp`, assets).href) : kindly)
  const words = document.createElement('span')
  words.className = 'words'
  button.title = label
  words.append(...(picture ? [kindly] : []), label)
  button.append(page, words)
  return button
}

const ENGINES: Record<string, string> = { document: 'word', sheet: 'grid', slides: 'deck' }
const REST_MS = 1500

const fetching = (assets: string) => {
  const begun = new Set<string>()
  return (kind: string) => {
    const engine = ENGINES[kind]
    if (!engine || begun.has(engine)) return
    begun.add(engine)
    for (const name of [`${kind}.js`, `${engine}.js`, `${engine}.wasm`, `${engine}.rest.wasm`]) void fetch(new URL(name, assets), { priority: 'low' }).then((answer) => answer.arrayBuffer(), () => begun.delete(engine))
  }
}

const placed = (button: HTMLButtonElement): HTMLLIElement => {
  const item = document.createElement('li')
  item.append(button)
  return item
}

export default function draw(surface: SurfaceArea<Shown>): void {
  const row = rowOf((height) => surface.send('height', height))
  const fetchEarly = fetching(surface.assets)
  const made = (tile: Tile) => {
    const button = drawn(tile, surface.assets)
    button.addEventListener('click', () => surface.send('new', tile.id))
    button.addEventListener('pointerenter', () => fetchEarly(tile.kind))
    button.addEventListener('focus', () => fetchEarly(tile.kind))
    return placed(button)
  }
  const show = ({ tiles, all, words }: Shown) => row(tiles.map(made), words, all)
  show(surface.data)
  surface.onData(show)
  const saving = (navigator as Navigator & { connection?: { saveData?: boolean } }).connection?.saveData
  if (!saving) setTimeout(() => fetchEarly(surface.data.tiles[0]?.kind ?? 'document'), REST_MS)
}
