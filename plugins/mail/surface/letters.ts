import '@a-cloud/ui/surface.css'
import './look.css'
import './letters.css'
import { icon, type IconName, type SurfaceArea } from '@a-cloud/ui/surface'
import { side } from './list/marks.ts'
import { face, isKey, made, marking } from './list/parts.ts'
import type { ClosedLetter, LetterHead, LettersData } from './list/types.ts'

type Send = (type: string, data?: string) => void

function addressOf(address: string): HTMLElement {
  const at = Math.max(address.lastIndexOf('@'), 0)
  const shown = made('span', 'address', address.slice(0, at))
  shown.append(document.createElement('wbr'), address.slice(at))
  return shown
}

function press(look: string, label: string, done: () => void, sign?: IconName): HTMLButtonElement {
  const button = made('button', look, sign ? '' : label)
  button.type = 'button'
  if (sign) {
    button.title = label
    button.setAttribute('aria-label', label)
    button.append(icon(sign))
  }
  button.addEventListener('click', done)
  return button
}

function closedOf(letter: ClosedLetter, marked: string[], send: Send): HTMLElement {
  const line = press('closed', '', () => send('open', letter.id))
  line.setAttribute('aria-label', letter.spoken)
  const name = made('span', 'name', letter.name)
  if (letter.draft) name.append(made('span', 'draft', letter.draft))
  const when = made('span', 'when')
  if (letter.files) when.append(icon('paperclip', { size: 14 }))
  if (letter.starred) when.append(icon('star', { size: 14 }))
  when.append(letter.when)
  const lead = made('span', 'lead')
  lead.dir = side(letter.preview)
  lead.append(...marking(letter.preview, marked))
  line.append(face(letter.face), name, lead, when)
  return line
}

function leaveOf(leave: NonNullable<LetterHead['leave']>, send: Send, follow: (link: string) => void): HTMLElement {
  if (leave.how === 'said') return made('span', 'left', leave.word)
  return press('leave', leave.word, () => (leave.how === 'ask' ? send('leave') : follow(leave.link)))
}

function headOf(head: LetterHead, send: Send, follow: (link: string) => void): HTMLElement {
  const line = made('div', 'head')
  const name = made('h3', 'name', head.name)
  const facts = press('facts ac-opens', '', () => send('facts'))
  facts.setAttribute('aria-expanded', String(head.open))
  facts.append(made('span', '', `${head.when} · ${head.to}`))
  const who = made('div', 'who')
  const { leave } = head
  who.append(name, ' ', addressOf(head.address), ...(leave ? [leaveOf(leave, send, follow)] : []), facts)
  const acts = made('div', 'acts')
  if (head.leaving) acts.append(made('span', 'leaving', head.leaving))
  const star = press('ac-icon-button ac-large star', head.star, () => send('star'), 'star')
  star.setAttribute('aria-pressed', String(head.starred))
  acts.append(star, press('ac-icon-button ac-large', head.answer, () => send('answer'), 'reply'))
  line.append(face(head.face), who, acts)
  return line
}

export default function draw(surface: SurfaceArea<LettersData>): void {
  const root = made('div', '')
  document.body.append(root)
  const send: Send = (type, data = '') => surface.send(type, data)
  let told = 0
  const measure = () => {
    const height = Math.ceil(root.getBoundingClientRect().height)
    if (height === told) return
    told = height
    surface.send('height', height)
  }
  const drawAll = ({ closed, head, line, marked }: LettersData) => {
    root.className = line === 'above' ? 'ruled' : line === 'below' ? 'last' : ''
    const held = document.activeElement?.className ?? ''
    root.replaceChildren(...closed.map((letter) => closedOf(letter, marked, send)), ...(head ? [headOf(head, send, (link) => void surface.open(link))] : []))
    if (held) root.querySelector<HTMLElement>(`[class="${held}"]`)?.focus({ preventScroll: true })
    measure()
  }
  new ResizeObserver(measure).observe(root)
  addEventListener('keydown', (event) => {
    if (isKey(event) && event.key.length === 1) send('key', event.key)
  })
  surface.onData(drawAll)
  drawAll(surface.data)
}
