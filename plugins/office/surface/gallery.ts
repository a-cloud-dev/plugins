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

export default function draw(surface: SurfaceArea<{ tiles: Tile[] }>): void {
  const grid = document.createElement('div')
  grid.id = 'gallery'
  document.body.append(grid)
  const show = ({ tiles }: { tiles: Tile[] }) => {
    const at = [...grid.children].indexOf(document.activeElement as Element)
    grid.replaceChildren(
      ...tiles.map((tile) => {
        const button = drawn(tile, surface.assets)
        button.addEventListener('click', () => surface.send('new', tile.id))
        return button
      }),
    )
    ;(grid.children[at] as HTMLElement | undefined)?.focus()
  }
  show(surface.data)
  surface.onData(show)
  new ResizeObserver(() => surface.send('height', Math.ceil(grid.getBoundingClientRect().height))).observe(grid)
}
