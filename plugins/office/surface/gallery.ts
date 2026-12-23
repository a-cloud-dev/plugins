import type { SurfaceArea } from '@a-cloud/ui/surface'
import './gallery.css'

type Tile = { id: string; label: string; kind: string; picture: string | null }

const drawn = ({ label, kind, picture }: Tile, assets: string): HTMLButtonElement => {
  const button = document.createElement('button')
  button.type = 'button'
  button.className = `tile ${kind}`
  const page = document.createElement('span')
  page.className = picture ? 'page' : 'page blank'
  if (picture) {
    const image = document.createElement('img')
    image.src = new URL(`${picture}.webp`, assets).href
    image.alt = ''
    page.append(image)
  }
  const words = document.createElement('span')
  words.textContent = label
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
    for (const name of ['editor.js', `${engine}.js`, `${engine}.wasm`]) void fetch(new URL(name, assets), { priority: 'low' }).then((answer) => answer.arrayBuffer(), () => begun.delete(engine))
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
