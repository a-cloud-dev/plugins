import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type ReactNode, type RefObject } from 'react'
import { Icon } from './icons.tsx'

type PopupProps = { anchor: RefObject<HTMLElement | null>; label: string; onClose: () => void; children: ReactNode; role?: string }

export function Popup({ anchor, label, onClose, children, role = 'dialog' }: PopupProps) {
  const box = useRef<HTMLDivElement>(null)
  const [opener] = useState(() => document.activeElement)
  const [place, setPlace] = useState<{ left: number; top: number } | null>(null)
  useLayoutEffect(() => {
    const from = anchor.current?.getBoundingClientRect()
    const own = box.current?.getBoundingClientRect()
    if (!from || !own) return
    const below = from.bottom + 4 + own.height <= innerHeight - 8
    setPlace({ left: Math.max(8, Math.min(from.right - own.width, innerWidth - own.width - 8)), top: Math.max(8, below ? from.bottom + 4 : from.top - own.height - 4) })
  }, [])
  useLayoutEffect(() => {
    const own = box.current
    return () => {
      if (document.hasFocus() && own?.contains(document.activeElement) && opener instanceof HTMLElement) opener.focus({ preventScroll: true })
    }
  }, [])
  useEffect(() => {
    const outside = (event: PointerEvent) => {
      if (event.target instanceof Node && !box.current?.contains(event.target) && !anchor.current?.contains(event.target)) onClose()
    }
    addEventListener('pointerdown', outside)
    addEventListener('blur', onClose)
    return () => {
      removeEventListener('pointerdown', outside)
      removeEventListener('blur', onClose)
    }
  }, [])
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key !== 'Escape') return
    event.preventDefault()
    event.stopPropagation()
    onClose()
  }
  return (
    <div ref={box} className="popup" role={role} aria-label={label} style={place ?? { opacity: 0, left: 0, top: 0 }} onKeyDown={onKeyDown}>
      {children}
    </div>
  )
}

export type Choice = { id: string; label: string; keys?: string; danger?: boolean; apart?: boolean; checked?: boolean }

export function Choices({ anchor, label, items, onChoose, onClose }: { anchor: RefObject<HTMLElement | null>; label: string; items: Choice[]; onChoose: (id: string) => void; onClose: () => void }) {
  const list = useRef<HTMLDivElement>(null)
  useEffect(() => list.current?.querySelector('button')?.focus(), [])
  const onKeyDown = (event: KeyboardEvent) => {
    const step = event.key === 'ArrowDown' ? 1 : event.key === 'ArrowUp' ? -1 : 0
    if (step === 0) return
    event.preventDefault()
    event.stopPropagation()
    const buttons = [...(list.current?.querySelectorAll('button') ?? [])]
    const at = buttons.findIndex((one) => one === document.activeElement)
    buttons[(at + step + buttons.length) % buttons.length]?.focus()
  }
  return (
    <Popup anchor={anchor} label={label} onClose={onClose} role="menu">
      <div ref={list} className="choices" onKeyDown={onKeyDown}>
        {items.map((item) => (
          <button
            key={item.id}
            type="button"
            role={item.checked === undefined ? 'menuitem' : 'menuitemradio'}
            aria-checked={item.checked}
            className={`choice${item.danger ? ' danger' : ''}${item.apart ? ' apart' : ''}`}
            onClick={() => {
              onClose()
              onChoose(item.id)
            }}
          >
            <span>{item.label}</span>
            {item.checked ? <Icon name="check" /> : null}
            {item.keys ? <kbd>{item.keys}</kbd> : null}
          </button>
        ))}
      </div>
    </Popup>
  )
}
