import type { SurfaceArea } from '@a-cloud/ui/surface'
import { drawingOf } from './core/drawings.ts'
import './gallery.css'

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

export default function draw(surface: SurfaceArea<{ tiles: Tile[] }>): void {
  const grid = document.createElement('div')
  grid.id = 'gallery'
  document.body.append(grid)
  const fetchEarly = fetching(surface.assets)
  const show = ({ tiles }: { tiles: Tile[] }) => {
    const at = [...grid.children].indexOf(document.activeElement as Element)
    grid.replaceChildren(
      ...tiles.map((tile) => {
        const button = drawn(tile, surface.assets)
        button.addEventListener('click', () => surface.send('new', tile.id))
        button.addEventListener('pointerenter', () => fetchEarly(tile.kind))
        button.addEventListener('focus', () => fetchEarly(tile.kind))
        return button
      }),
    )
    ;(grid.children[at] as HTMLElement | undefined)?.focus()
  }
  show(surface.data)
  surface.onData(show)
  const saving = (navigator as Navigator & { connection?: { saveData?: boolean } }).connection?.saveData
  if (!saving) setTimeout(() => fetchEarly(surface.data.tiles[0]?.kind ?? 'document'), REST_MS)
  new ResizeObserver(() => surface.send('height', Math.ceil(grid.getBoundingClientRect().height))).observe(grid)
}
