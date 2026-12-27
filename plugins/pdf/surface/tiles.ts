import { icon, type IconName, type SurfaceArea } from '@a-cloud/ui/surface'
import '@a-cloud/ui/surface.css'
import { rowOf, type RowWords } from '../../../kit/shared/surface/row.ts'
import './tiles.css'

type Tile = { id: string; label: string; icon: IconName; tone: string; marked?: boolean; held?: boolean }
type Words = RowWords & { more: string; pin: string; unpin: string; forget: string }
type Shown = { look: 'ways' | 'pages'; words: Words; tiles: Tile[] }
type Area = SurfaceArea<Shown>

const REST_MS = 1500

function make<Name extends keyof HTMLElementTagNameMap>(name: Name, className: string, ...inside: (Node | string)[]): HTMLElementTagNameMap[Name] {
  const made = document.createElement(name)
  made.className = className
  made.append(...inside)
  return made
}

function bringing(surface: Area) {
  const bring = async (file: File | undefined, busy: (on: boolean) => void) => {
    if (!file) return
    if (!file.name.toLowerCase().endsWith('.pdf')) return surface.send('device', { id: '', name: file.name })
    busy(true)
    try {
      surface.send('device', { id: await surface.upload(file.name, file), name: file.name })
    } catch {
      surface.send('failed')
    } finally {
      busy(false)
    }
  }
  const choose = (busy: (on: boolean) => void) => {
    const input = document.createElement('input')
    Object.assign(input, { type: 'file', accept: 'application/pdf' })
    input.addEventListener('change', () => void bring(input.files?.[0], busy))
    input.click()
  }
  return { bring, choose }
}

function dropping(take: (file: File | undefined) => void): void {
  const root = document.documentElement
  const over = (on: boolean) => root.classList.toggle('over', on)
  addEventListener('dragover', (event) => {
    event.preventDefault()
    over(event.dataTransfer?.types.includes('Files') === true)
  })
  addEventListener('dragleave', ({ relatedTarget }) => relatedTarget === null && over(false))
  addEventListener('drop', (event) => {
    event.preventDefault()
    over(false)
    take(event.dataTransfer?.files[0])
  })
}

function fetching(assets: string) {
  let begun = false
  return () => {
    if (begun) return
    begun = true
    for (const name of ['view.js', 'view.wasm']) void fetch(new URL(name, assets), { priority: 'low' }).then((answer) => answer.arrayBuffer()).catch(() => (begun = false))
  }
}

function more(surface: Area, tile: Tile, item: HTMLLIElement): HTMLButtonElement {
  const button = make('button', 'ac-icon-button more', icon('more'))
  button.type = 'button'
  button.setAttribute('aria-label', surface.data.words.more.replace('{name}', tile.label))
  button.setAttribute('aria-haspopup', 'menu')
  const ask = async (at: Element | { x: number; y: number }) => {
    const { pin, unpin, forget } = surface.data.words
    const chosen = await surface.menu([{ id: 'pin', label: tile.marked ? unpin : pin, icon: 'bookmark' }, { id: 'forget', label: forget, icon: 'close' }], { at, label: tile.label })
    if (chosen) surface.send(chosen, tile.id)
  }
  button.addEventListener('click', () => void ask(button))
  item.addEventListener('contextmenu', (event) => {
    event.preventDefault()
    void ask(event.clientX || event.clientY ? { x: event.clientX, y: event.clientY } : button)
  })
  surface.onHold(item, () => void ask(button))
  return button
}

function drawn(surface: Area, tile: Tile, press: (tile: Tile, button: HTMLButtonElement) => void): HTMLLIElement {
  const words = make('span', 'words', ...(tile.marked ? [icon('bookmark', { size: 14, filled: true })] : []), make('span', 'name', tile.label))
  const button = make('button', 'tile', make('span', 'sheet', make('span', 'sign', icon(tile.icon, { size: tile.held ? 40 : 24 }))), words)
  button.type = 'button'
  button.title = tile.label
  button.style.setProperty('--tone', `var(--signal-${tile.tone})`)
  button.addEventListener('click', () => press(tile, button))
  const item = make('li', '', button)
  if (tile.held) item.append(more(surface, tile, item))
  return item
}

export default function draw(surface: Area): void {
  const { bring, choose } = bringing(surface)
  const fetchEarly = fetching(surface.assets)
  const press = (tile: Tile, button: HTMLButtonElement) => {
    if (surface.data.look === 'pages') return surface.send('open', tile.id)
    if (tile.id === 'device') return choose((busy) => button.toggleAttribute('data-busy', busy))
    surface.send('way', tile.id)
  }
  const show = rowOf((height) => surface.send('height', height))
  const draw = ({ tiles, words, look }: Shown) => {
    document.documentElement.dataset.look = look
    show(tiles.map((tile) => drawn(surface, tile, press)), words)
  }
  draw(surface.data)
  surface.onData(draw)
  document.body.addEventListener('pointerover', fetchEarly, { once: true })
  document.body.addEventListener('focusin', fetchEarly, { once: true })
  const saving = (navigator as Navigator & { connection?: { saveData?: boolean } }).connection?.saveData
  if (!saving && surface.data.look === 'pages') setTimeout(fetchEarly, REST_MS)
  dropping((file) => void bring(file, (busy) => document.body.toggleAttribute('data-busy', busy)))
}
