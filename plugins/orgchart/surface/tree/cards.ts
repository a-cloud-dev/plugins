import { avatarLook, icon } from '@a-cloud/ui/surface'
import type { Seat } from '../../page/shared/chart.ts'
import type { Camera } from './camera.ts'
import { fill, type Board } from './kinds.ts'
import type { Placed } from './layout.ts'
import { FAR, isSeen, seen } from './lines.ts'

type Card = { element: HTMLElement; told: string }
export type Cards = { draw: (board: Board, camera: Camera, texts: Record<string, string>) => void; of: (id: number) => HTMLElement | undefined; clear: () => void }

const made = (tag: string, name: string, text = ''): HTMLElement => {
  const element = document.createElement(tag)
  element.className = name
  element.textContent = text
  return element
}

export const stripe = (department: string): string => (department === '' ? 'transparent' : `var(--signal-${avatarLook(department, true).signal})`)

function faces(seat: Seat): HTMLElement {
  const all = made('span', 'faces')
  all.setAttribute('aria-hidden', 'true')
  if (seat.people.length === 0) {
    const open = made('span', 'face open')
    open.append(icon('user', { size: 16 }))
    all.append(open)
  }
  for (const name of seat.people.slice(0, 2)) {
    const look = avatarLook(name)
    const face = made('span', 'face', look.initials)
    Object.assign(face.style, { background: look.background, color: look.color })
    all.append(face)
  }
  return all
}

function drawn(seat: Seat, isOpen: boolean, texts: Record<string, string>): HTMLElement {
  const card = made('div', 'seat')
  const isVacant = seat.people.length === 0
  card.dataset.seat = String(seat.id)
  card.classList.toggle('vacant', isVacant)
  card.style.setProperty('--stripe', stripe(seat.department))
  const words = made('span', 'words')
  words.append(made('span', 'name', seat.label), made('span', 'title', isVacant ? (texts.open ?? '') : seat.title))
  card.append(faces(seat), words)
  if (seat.team.length > 0) {
    const toggle = made('button', 'toggle', String(seat.below))
    toggle.tabIndex = -1
    toggle.setAttribute('aria-hidden', 'true')
    toggle.title = fill(isOpen ? texts.close : texts.show, { n: seat.below })
    toggle.append(icon(isOpen ? 'arrow-up' : 'arrow-down', { size: 12 }))
    card.append(toggle)
  }
  return card
}

function tell(card: HTMLElement, { seat, isOpen }: Placed, tops: Seat[], texts: Record<string, string>): void {
  const beside = seat.lead?.team ?? tops
  const place = beside.indexOf(seat)
  const parts = [seat.label, seat.people.length === 0 ? texts.open : seat.title, seat.department, seat.below > 0 ? fill(texts.below, { n: seat.below }) : '']
  card.setAttribute('role', 'treeitem')
  card.setAttribute('aria-label', parts.filter(Boolean).join(', '))
  card.setAttribute('aria-level', String(seat.depth + 1))
  card.setAttribute('aria-setsize', String(Math.max(1, beside.length)))
  card.setAttribute('aria-posinset', String(Math.max(0, place) + 1))
  if (seat.team.length > 0) card.setAttribute('aria-expanded', String(isOpen))
}

export function cardsIn(world: HTMLElement): Cards {
  const held = new Map<number, Card>()
  let hadFocus = false
  const isFocused = () => world.contains(document.activeElement)
  const draw: Cards['draw'] = (board, camera, texts) => {
    const box = seen(camera, 200)
    const isFar = camera.scale < FAR
    const isWanted = (one: Placed) => one.seat.id === board.focus || one.seat.id === board.chosen || (!isFar && isSeen(one, box))
    const wanted = board.drawing.places.filter(isWanted)
    const ids = new Set(wanted.map(({ seat }) => seat.id))
    hadFocus ||= isFocused()
    for (const [id, card] of held) {
      if (ids.has(id)) continue
      card.element.remove()
      held.delete(id)
    }
    let last: HTMLElement | null = null
    for (const one of wanted) {
      const { seat, isOpen } = one
      const told = `${seat.label}|${seat.title}|${seat.department}|${isOpen}|${seat.below}|${seat.depth}|${seat.lead?.team.indexOf(seat)}|${seat.lead?.team.length}`
      let card = held.get(seat.id)
      if (card?.told !== told) {
        const element = drawn(seat, isOpen, texts)
        tell(element, one, board.tops, texts)
        card?.element.replaceWith(element)
        card = { element, told }
        held.set(seat.id, card)
      }
      if (last === null ? world.firstElementChild !== card.element : last.nextElementSibling !== card.element) {
        if (last === null) world.prepend(card.element)
        else last.after(card.element)
      }
      last = card.element
      card.element.style.left = `${one.x}px`
      card.element.style.top = `${one.y}px`
      card.element.tabIndex = seat.id === board.focus ? 0 : -1
      card.element.setAttribute('aria-selected', String(seat.id === board.chosen))
    }
    if (hadFocus && !isFocused() && board.focus !== null) held.get(board.focus)?.element.focus({ preventScroll: true })
    hadFocus = false
  }
  const clear = () => {
    hadFocus = isFocused()
    for (const card of held.values()) card.element.remove()
    held.clear()
  }
  return { draw, clear, of: (id) => held.get(id)?.element }
}
