import '@a-cloud/ui/surface.css'
import './look.css'
import './mail.css'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { drawBlocks, hasOwnLook, type Hands } from './mail/blocks.ts'
import type { MailData } from './mail/types.ts'
import { isKey, markWithin } from './list/parts.ts'

const TALLEST = 4000

export default function draw(surface: SurfaceArea<MailData>): void {
  const root = document.createElement('main')
  document.body.append(root)
  const pictures = new Map<string, Promise<string>>()
  let told = 0
  let shown = ''

  const measure = () => {
    for (const table of root.querySelectorAll<HTMLTableElement>('table[data-room]')) table.classList.toggle('stacked', Number(table.dataset.room) > innerWidth)
    const height = Math.ceil(root.getBoundingClientRect().height) + (document.documentElement.scrollWidth > innerWidth ? 14 : 0)
    if (height === told) return
    told = height
    document.body.style.overflowY = height > TALLEST ? 'auto' : 'hidden'
    surface.send('height', height)
  }
  const sourceOf = (key: string): Promise<string> => {
    const known = pictures.get(key)
    if (known) return known
    const made = surface.read(key).then((bytes) => URL.createObjectURL(new Blob([bytes])))
    pictures.set(key, made)
    made.catch(() => pictures.delete(key))
    return made
  }
  const dress = () => {
    for (const image of root.querySelectorAll<HTMLImageElement>('img:not([src])')) {
      const key = image.dataset.key ?? ''
      if (!surface.files.includes(key)) continue
      image.addEventListener('load', measure, { once: true })
      void sourceOf(key).then((source) => (image.src = source), () => undefined)
    }
  }
  const hands: Hands = {
    follow: (address) => (/^mailto:/i.test(address) ? surface.send('write', address) : void surface.open(address)),
    keyOf: (number) => surface.data.pictures[String(number)] ?? '',
  }
  const drawAll = (data: MailData) => {
    const text = JSON.stringify(data)
    if (text === shown) return
    shown = text
    root.className = hasOwnLook(data.blocks) ? 'own' : ''
    root.replaceChildren(...drawBlocks(data.blocks, data.quoted, hands))
    markWithin(root, data.marked)
    const more = root.querySelector('details')
    if (more?.querySelector('mark') && !root.querySelector(':scope > :not(details) mark, :scope > mark')) more.open = true
    dress()
    measure()
  }

  new ResizeObserver(measure).observe(root)
  root.addEventListener('toggle', measure, true)
  addEventListener('keydown', (event) => {
    if (isKey(event) && event.key.length === 1) surface.send('key', event.key)
  })
  surface.onData(drawAll)
  surface.onFiles(dress)
  drawAll(surface.data)
}
