import '@a-cloud/ui/surface.css'
import './look.css'
import './tiles.css'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import type { Tile, TilesData } from './list/types.ts'

const made = (name: string, look: string, text = ''): HTMLElement => {
  const element = document.createElement(name)
  element.className = look
  element.textContent = text
  return element
}

function drawn(tile: Tile, open: () => void): HTMLLIElement {
  const line = document.createElement('li')
  const button = document.createElement('button')
  button.type = 'button'
  button.className = 'tile'
  button.title = `${tile.kind} ${tile.name}, ${tile.size}`
  button.setAttribute('aria-label', button.title)
  button.dataset.key = tile.key
  const words = made('span', 'words')
  words.append(made('span', 'name', tile.name), made('span', 'size', tile.size))
  button.append(made('span', 'kind', tile.kind), words)
  button.addEventListener('click', open)
  line.append(button)
  return line
}

export default function draw(surface: SurfaceArea<TilesData>): void {
  const list = document.createElement('ul')
  list.setAttribute('role', 'list')
  document.body.append(list)
  const pictures = new Map<string, string>()
  const asked = new Set<string>()

  const dress = () => {
    for (const button of list.querySelectorAll<HTMLElement>('.tile')) {
      const source = pictures.get(button.dataset.key ?? '')
      if (!source || button.classList.contains('pictured')) continue
      button.classList.add('pictured')
      button.style.setProperty('background-image', `url(${source})`)
    }
  }
  const fetchAll = async () => {
    for (const key of surface.files.filter((name) => !asked.has(name))) {
      asked.add(key)
      try {
        pictures.set(key, URL.createObjectURL(new Blob([await surface.read(key)])))
        dress()
      } catch {
        asked.delete(key)
      }
    }
  }
  let told = 0
  const measure = () => {
    const height = Math.ceil(list.getBoundingClientRect().height)
    if (height === told) return
    told = height
    surface.send('height', height)
  }
  const drawAll = (data: TilesData) => {
    list.replaceChildren(...data.tiles.map((tile) => drawn(tile, () => surface.send('open', tile.key))))
    dress()
    measure()
  }

  new ResizeObserver(measure).observe(list)
  surface.onData(drawAll)
  surface.onFiles(() => void fetchAll())
  drawAll(surface.data)
  void fetchAll()
}
