import '@a-cloud/ui/surface.css'
import { icon, type IconName, type SurfaceArea } from '@a-cloud/ui/surface'
import './paper.css'
import { Photo } from './parts/photo.ts'
import { Reader, type Trouble } from './parts/reader.ts'
import { Sheets } from './parts/sheets.ts'

type Word = Trouble | 'pages' | 'page' | 'of' | 'back' | 'on' | 'closer' | 'wider' | 'loading' | 'empty'
type Leaf = { number: number; text: string }
export type Paper = { file: string; version: string; look: 'pages' | 'picture' | 'words'; text: Leaf[] | null; next: string; words: Record<Word, string> }

const made = (id: string, inside: HTMLElement): HTMLElement => {
  const element = document.createElement('div')
  element.id = id
  inside.append(element)
  return element
}

const filled = (text: string, values: Record<string, number>): string => text.replace(/\{(\w+)\}/g, (_, name: string) => String(values[name] ?? ''))

const LETTERS = 'ejkxsydant[]+_'

const keyOf = ({ key, ctrlKey, metaKey, altKey, shiftKey }: KeyboardEvent): string => {
  const isWith = ctrlKey || metaKey
  if (key === 'Enter') return isWith ? 'mod+enter' : 'enter'
  if (isWith && key === 'z' && !shiftKey) return 'mod+z'
  const isOwn = key.length === 1 && LETTERS.includes(key)
  return isOwn && !metaKey && (!ctrlKey || altKey) ? key : ''
}

export default function draw(surface: SurfaceArea<Paper>): void {
  const word = (name: Word) => surface.data.words[name]
  const paper = made('paper', document.body)
  const room = made('room', paper)
  const bar = made('bar', paper)
  const said = made('said', room)
  room.tabIndex = 0
  room.setAttribute('role', 'region')
  room.setAttribute('aria-label', word('pages'))
  said.setAttribute('role', 'status')
  const button = (name: 'back' | 'on' | 'closer' | 'wider', look: IconName, press: () => void) => {
    const element = document.createElement('button')
    element.className = 'ac-icon-button'
    element.setAttribute('aria-label', word(name))
    element.title = word(name)
    element.append(icon(look))
    element.onclick = press
    bar.append(element)
  }
  const reader = new Reader(surface.assets)
  const sheets = new Sheets(room, (page) => filled(word('page'), { number: page }), (page, all) => (place.textContent = filled(word('of'), { page, all })))
  button('back', 'arrow-up', () => sheets.step(-1))
  const place = made('place', bar)
  button('on', 'arrow-down', () => sheets.step(1))
  button('wider', 'zoom-out', () => sheets.closer(-1))
  button('closer', 'zoom-in', () => sheets.closer(1))

  let shown = ''
  let photo: Photo | null = null
  const written: HTMLElement[] = []
  const write = (leaves: Leaf[]) => {
    for (const { number, text } of leaves) {
      const leaf = document.createElement('article')
      leaf.className = 'words'
      leaf.setAttribute('aria-label', filled(word('page'), { number }))
      leaf.textContent = text || word('empty')
      written.push(leaf)
    }
    room.append(...written)
    room.scrollTo(0, 0)
  }
  const wipe = () => {
    sheets.clear()
    written.splice(0).forEach((leaf) => leaf.remove())
    photo?.close()
    photo = null
  }
  let ahead: { file: string; bytes: Promise<ArrayBuffer> } | null = null
  const open = async () => {
    const { file, version, look, text, next } = surface.data
    const key = `${file} ${version} ${text === null}`
    if (key === shown || (look !== 'words' && !surface.files.includes(file))) return
    shown = key
    wipe()
    bar.hidden = look === 'words'
    place.textContent = ''
    said.hidden = false
    said.textContent = word('loading')
    if (look === 'words') {
      said.hidden = text !== null
      if (text) write(text)
      return
    }
    const bytes = await (ahead?.file === file ? ahead.bytes : surface.read(file)).catch(() => null)
    if (shown !== key) return
    const opened = bytes && look === 'picture' ? await Photo.open(bytes) : null
    const found = look === 'picture' ? (opened?.sheets ?? 'damaged') : bytes ? await reader.open(bytes) : 'unloaded'
    if (shown !== key) return opened?.close()
    photo = opened
    if (typeof found === 'string') {
      said.textContent = word(found)
    } else {
      said.hidden = true
      sheets.show(found, opened ?? reader)
    }
    if (next && surface.files.includes(next)) {
      ahead = { file: next, bytes: surface.read(next) }
      ahead.bytes.catch(() => (ahead = null))
    }
  }
  surface.onData(() => void open())
  surface.onFiles(() => void open())
  addEventListener('keydown', (event) => {
    const keys = keyOf(event)
    if (keys === '' || (keys === 'enter' && event.target instanceof HTMLButtonElement)) return
    event.preventDefault()
    surface.send('key', keys)
  })
  surface.onFocus(() => room.focus())
  surface.onMessage(({ type }) => {
    if (type === 'on') sheets.step(1)
    if (type === 'back') sheets.step(-1)
    if (type === 'closer') sheets.closer(1)
    if (type === 'wider') sheets.closer(-1)
  })
  void open()
}
