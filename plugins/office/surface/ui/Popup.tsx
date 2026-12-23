import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type ReactNode, type RefObject } from 'react'
import { createPortal } from 'react-dom'

type Props = { anchor: RefObject<HTMLElement | null>; onClose: () => void; children: ReactNode; label: string; role?: 'menu' | 'dialog' | 'listbox'; focus?: boolean; side?: boolean }

const EDGE = 8
const CHOICES = '[role^=menuitem]:not(:disabled), [role=option]:not(:disabled), button:not(:disabled), input:not(:disabled), select:not(:disabled)'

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

function step(event: KeyboardEvent<HTMLElement>): void {
  const choices = choicesIn(event.currentTarget)
  const at = choices.indexOf(document.activeElement as HTMLElement)
  const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: choices.length - 1 }[event.key]
  if (to === undefined || document.activeElement instanceof HTMLInputElement) return
  event.preventDefault()
  choices[(to + choices.length) % choices.length]?.focus()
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
    if (ready && focus && box.current) (box.current.querySelector<HTMLElement>(':scope > [role^=menuitem]:not(:disabled)') ?? choicesIn(box.current)[0])?.focus({ preventScroll: true })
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
      {children}
    </div>,
    anchor.current?.closest('dialog') ?? document.body,
  )
}
