import type { SurfaceArea } from '@a-cloud/ui/surface'
import './overview.css'

type Sign = 'done' | 'edit' | 'new' | 'due'
type Data = {
  numbers: { id: string; sign: Sign; signal: string; count: number; words: string }[]
  title: string
  parts: { id: string; name: string; signal: string; count: number; share: string }[]
}

const SIGNS: Record<Sign, string> = {
  done: 'M21.8 10A10 10 0 1 1 17 3.3 M9 11l3 3L22 4',
  edit: 'M12 20h9 M16.4 3.6a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z',
  new: 'M12 5v14 M5 12h14',
  due: 'M8 2v4 M16 2v4 M3 10h18 M5 4h14a2 2 0 0 1 2 2v13a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2Z',
}

function made<K extends keyof HTMLElementTagNameMap>(tag: K, name: string, ...inside: (Node | string)[]): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag)
  if (name !== '') element.className = name
  element.append(...inside)
  return element
}

function drawn(sign: Sign): SVGSVGElement {
  const space = 'http://www.w3.org/2000/svg'
  const picture = document.createElementNS(space, 'svg')
  const line = document.createElementNS(space, 'path')
  const look = { width: '20', height: '20', viewBox: '0 0 24 24', fill: 'none', stroke: 'currentColor', 'stroke-width': '2', 'stroke-linecap': 'round', 'stroke-linejoin': 'round', 'aria-hidden': 'true' }
  for (const [name, value] of Object.entries(look)) picture.setAttribute(name, value)
  line.setAttribute('d', SIGNS[sign])
  picture.append(line)
  return picture
}

export default function draw(surface: SurfaceArea<Data>): void {
  const root = made('main', '')
  const press = (element: HTMLButtonElement, id: string, signal: string) => {
    element.type = 'button'
    element.dataset.id = `${element.className} ${id}`
    element.style.setProperty('--tint', `var(--signal-${signal})`)
    element.onclick = () => surface.send('open', id)
    return element
  }
  const number = ({ id, sign, signal, count, words }: Data['numbers'][number]) =>
    press(made('button', 'number', made('span', 'sign', drawn(sign)), made('strong', '', String(count)), made('span', 'words', words)), id, signal)
  const piece = ({ id, name, signal, count, share }: Data['parts'][number]) => {
    const element = press(made('button', 'piece'), id, signal)
    element.style.flex = `${count} 1 0`
    element.title = `${name}: ${count} (${share})`
    element.tabIndex = -1
    element.ariaHidden = 'true'
    return element
  }
  const named = ({ id, name, signal, count, share }: Data['parts'][number]) => press(made('button', 'entry', made('i', ''), name, made('span', '', `${count} · ${share}`)), id, signal)
  const show = (data: Data) => {
    const focused = (document.activeElement as HTMLElement | null)?.dataset.id
    root.replaceChildren(made('div', 'numbers', ...data.numbers.map(number)))
    if (data.parts.length > 0) root.append(made('section', '', made('h2', '', data.title), made('div', 'bar', ...data.parts.map(piece)), made('div', 'legend', ...data.parts.map(named))))
    if (focused) [...root.querySelectorAll('button')].find((element) => element.dataset.id === focused)?.focus()
  }
  document.body.append(root)
  show(surface.data)
  surface.onData(show)
  new ResizeObserver(() => surface.send('height', Math.ceil(root.getBoundingClientRect().height))).observe(root)
}
