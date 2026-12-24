import { createContext, use, useEffect, useLayoutEffect, useRef, useState, type AriaAttributes, type AriaRole, type KeyboardEvent, type ReactNode, type RefObject } from 'react'
import { createPortal } from 'react-dom'

type Props = { anchor: RefObject<HTMLElement | null>; onClose: () => void; children: ReactNode; label: string; role?: 'menu' | 'dialog' | 'listbox'; focus?: boolean; side?: boolean }

const EDGE = 8
const CHOICES = '[role^=menuitem]:not(:disabled), [role=option]:not(:disabled), button:not(:disabled), input:not(:disabled), select:not(:disabled)'

const DOWNWARDS: Readonly<Record<string, number>> = { ArrowDown: 1, ArrowUp: -1 }
const SIDEWARDS: Readonly<Record<string, number>> = { ArrowRight: 1, ArrowLeft: -1 }

export const MenuContext = createContext(false)

export function useChoice(): (on?: boolean, one?: boolean) => AriaAttributes & { role?: AriaRole } {
  const inMenu = use(MenuContext)
  return (on, one = false) => {
    if (!inMenu) return { 'aria-pressed': on }
    return { role: on === undefined ? 'menuitem' : one ? 'menuitemradio' : 'menuitemcheckbox', 'aria-checked': on }
  }
}

const ENTRY = ':is(:scope, :scope > [role]) > .entry:not(:disabled)'

export const choicesIn = (element: HTMLElement): HTMLElement[] => [...element.querySelectorAll<HTMLElement>(CHOICES)]

function placed(anchor: DOMRect, box: DOMRect, side: boolean): { left: number; top: number; maxHeight: number } {
  const wantedLeft = side ? anchor.right : anchor.left
  const left = Math.max(EDGE, Math.min(wantedLeft, innerWidth - box.width - EDGE))
  const below = side ? anchor.top : anchor.bottom + 2
  const fits = below + box.height <= innerHeight - EDGE
  const above = anchor.top - 2 - box.height
  if (fits || (side ? innerHeight - EDGE - box.height : above) < EDGE) return { left, top: below, maxHeight: innerHeight - below - EDGE }
  return { left, top: side ? innerHeight - EDGE - box.height : above, maxHeight: box.height }
}

function beside(choices: readonly HTMLElement[], from: Element, way: number): HTMLElement | undefined {
  const here = from.getBoundingClientRect()
  const next = choices[choices.indexOf(from as HTMLElement) + way]
  const room = next?.getBoundingClientRect()
  return room && room.top < here.bottom && room.bottom > here.top ? next : undefined
}

function upright(choices: readonly HTMLElement[], from: Element, way: number): HTMLElement | undefined {
  const here = from.getBoundingClientRect()
  const far = choices
    .map((choice) => ({ choice, room: choice.getBoundingClientRect() }))
    .map(({ choice, room }) => ({ choice, away: way > 0 ? room.top - here.bottom : here.top - room.bottom, aside: Math.abs(room.left - here.left) }))
    .filter(({ away }) => away > -2)
  const nearest = Math.min(...far.map(({ away }) => away))
  return far.filter(({ away }) => away < nearest + 4).sort((one, other) => one.aside - other.aside)[0]?.choice
}

function step(event: KeyboardEvent<HTMLElement>): void {
  const choices = choicesIn(event.currentTarget)
  const from = document.activeElement
  if (from instanceof HTMLInputElement) return
  const [down, right] = [DOWNWARDS[event.key], SIDEWARDS[event.key]]
  let next: HTMLElement | undefined
  if (event.key === 'Home' || down) next = down === -1 ? choices.at(-1) : choices[0]
  if (event.key === 'End') next = choices.at(-1)
  if (from && (down || right)) next = (down ? upright(choices, from, down) : beside(choices, from, right ?? 1)) ?? next
  if (!next) return
  event.preventDefault()
  next.focus()
}

export function Popup({ anchor, onClose, children, label, role = 'menu', focus = true, side = false }: Props) {
  const box = useRef<HTMLDivElement>(null)
  const [spot, setSpot] = useState<{ left: number; top: number; maxHeight: number } | null>(null)
  const close = useRef(onClose)
  close.current = onClose
  useLayoutEffect(() => {
    if (!box.current || !anchor.current) return
    setSpot(placed(anchor.current.getBoundingClientRect(), box.current.getBoundingClientRect(), side))
  }, [anchor, side])
  const ready = spot !== null
  useEffect(() => {
    if (ready && focus && box.current) (box.current.querySelector<HTMLElement>(ENTRY) ?? choicesIn(box.current)[0])?.focus({ preventScroll: true })
  }, [ready, focus])
  useEffect(() => {
    const outside = ({ target }: Event) => {
      const element = target as Element
      if (box.current?.contains(element) || anchor.current?.contains(element) || element.closest?.('[data-popup]')) return
      close.current()
    }
    addEventListener('pointerdown', outside, true)
    const away = () => close.current()
    addEventListener('blur', away)
    return () => {
      removeEventListener('pointerdown', outside, true)
      removeEventListener('blur', away)
    }
  }, [anchor])
  return createPortal(
    <div
      ref={box}
      data-popup=""
      className="popup"
      role={role}
      aria-label={label}
      style={spot ?? { left: 0, top: 0, visibility: 'hidden' }}
      onKeyDown={(event) => {
        event.stopPropagation()
        if (event.key === 'Escape' || (event.key === 'ArrowLeft' && side)) {
          event.preventDefault()
          onClose()
          anchor.current?.focus()
        } else step(event)
      }}
    >
      <MenuContext value={role === 'menu'}>{children}</MenuContext>
    </div>,
    anchor.current?.closest('dialog') ?? document.body,
  )
}
