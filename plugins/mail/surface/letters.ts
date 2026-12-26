import './letters.css'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { icon, type Glyph } from './list/icons.ts'
import { isKey, made, marking, tagged } from './list/parts.ts'
import type { ClosedLetter, LetterHead, LettersData, LettersTop } from './list/types.ts'

type Send = (type: string, data?: string) => void

const TONES = ['blue', 'green', 'violet', 'orange', 'teal', 'pink', 'indigo', 'amber']

function face(name: string): HTMLElement {
  const sum = [...name].reduce((total, letter) => total + (letter.codePointAt(0) ?? 0), 0)
  const words = name.split(/[\s@.]+/).filter(Boolean)
  const first = [words[0], words.length > 1 ? words.at(-1) : ''].map((word) => [...(word ?? '')][0] ?? '').join('')
  const held = made('span', 'face', first.toUpperCase())
  held.setAttribute('aria-hidden', 'true')
  held.style.setProperty('--tone', `var(--signal-${TONES[sum % TONES.length]}, var(--muted-foreground))`)
  return held
}

function press(look: string, label: string, done: () => void, glyph?: Glyph): HTMLButtonElement {
  const button = made('button', look, glyph ? '' : label)
  button.type = 'button'
  if (glyph) {
    button.title = label
    button.setAttribute('aria-label', label)
    button.append(icon(glyph))
  }
  button.addEventListener('click', done)
  return button
}

function topOf(top: LettersTop, marked: string[], send: Send): HTMLElement {
  const line = made('header', 'top')
  const title = made('h2', 'subject')
  title.append(...marking(top.subject, marked), ...top.labels.map(tagged))
  const previous = press('sign', top.words.previous, () => send('previous'), 'left')
  const next = press('sign', top.words.next, () => send('next'), 'right')
  previous.disabled = !top.previous
  next.disabled = !top.next
  line.append(press('sign', top.words.back, () => send('back'), 'back'), title, made('span', 'at', top.at), previous, next)
  return line
}

function closedOf(letter: ClosedLetter, marked: string[], send: Send): HTMLElement {
  const line = press('closed', '', () => send('open', letter.id))
  line.setAttribute('aria-label', letter.spoken)
  const name = made('span', 'name', letter.name)
  if (letter.draft) name.append(made('span', 'draft', letter.draft))
  const when = made('span', 'when')
  if (letter.files) when.append(icon('clip'))
  if (letter.starred) when.append(icon('star'))
  when.append(letter.when)
  const lead = made('span', 'lead')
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
  const facts = press('facts', '', () => send('facts'))
  facts.setAttribute('aria-expanded', String(head.open))
  facts.append(made('span', '', `${head.when} · ${head.to}`), icon(head.open ? 'up' : 'down'))
  const who = made('div', 'who')
  const { leave } = head
  who.append(name, ' ', made('span', 'address', head.address), ...(leave ? [leaveOf(leave, send, follow)] : []), facts)
  const acts = made('div', 'acts')
  if (head.leaving) acts.append(made('span', 'leaving', head.leaving))
  const star = press('sign star', head.star, () => send('star'), 'star')
  star.setAttribute('aria-pressed', String(head.starred))
  acts.append(star, press('sign', head.answer, () => send('answer'), 'answer'))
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
  const drawAll = ({ top, closed, head, line, marked }: LettersData) => {
    root.className = line === 'above' ? 'ruled' : line === 'below' ? 'last' : ''
    const held = document.activeElement?.className ?? ''
    root.replaceChildren(...(top ? [topOf(top, marked, send)] : []), ...closed.map((letter) => closedOf(letter, marked, send)), ...(head ? [headOf(head, send, (link) => void surface.open(link))] : []))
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
