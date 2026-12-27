import { useEffect, useRef, useState, type KeyboardEvent, type RefObject } from 'react'
import { useWords } from '../core/words.ts'
import { BY_KEYS, POINTS, type Press } from './gesture.ts'
import { useFrame, useHost } from './host.ts'
import { MEASURES } from './measuring.ts'

type Spot = { x: number; y: number }
type Handlers = { onPointerDown: (press: Press) => void; onPointerMove: (press: Press) => void; onPointerUp: () => void; onPointerCancel: () => void }

const STEP = 8
const ROOM = 48
const WITHOUT = new Set(['select', 'hand', 'content'])
const WAYS: Record<string, readonly [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }

function pressAt(box: HTMLDivElement, { x, y }: Spot): Press {
  const paper = box.firstElementChild?.getBoundingClientRect() ?? new DOMRect()
  return { button: 0, target: box, clientX: paper.left + x, clientY: paper.top + y, pointerType: 'mouse', pointerId: BY_KEYS, movementX: 0, movementY: 0 }
}

function middle(box: HTMLDivElement): Spot {
  const paper = box.firstElementChild?.getBoundingClientRect() ?? new DOMRect()
  const seen = box.getBoundingClientRect()
  return { x: seen.left + seen.width / 2 - paper.left, y: seen.top + seen.height / 3 - paper.top }
}

function reveal(box: HTMLDivElement, press: Press): void {
  const seen = box.getBoundingClientRect()
  box.scrollTop += Math.min(0, press.clientY - seen.top - ROOM) + Math.max(0, press.clientY - seen.bottom + ROOM)
  box.scrollLeft += Math.min(0, press.clientX - seen.left - ROOM) + Math.max(0, press.clientX - seen.right + ROOM)
}

export function usePointer(box: RefObject<HTMLDivElement | null>, handlers: Handlers) {
  const tool = useFrame((frame) => frame.tool)
  const { frame } = useHost()
  const [spot, setSpot] = useState<Spot | null>(null)
  const [held, setHeld] = useState(false)
  const reading = useRef(false)
  const leave = () => {
    if (held) handlers.onPointerCancel()
    reading.current = false
    setHeld(false)
    setSpot(null)
  }
  useEffect(leave, [tool])
  const enter = (element: HTMLDivElement, at: Spot) => {
    setSpot(at)
    if (held) {
      setHeld(false)
      return handlers.onPointerUp()
    }
    handlers.onPointerDown(pressAt(element, at))
    if (POINTS.has(tool)) return handlers.onPointerUp()
    setHeld(true)
  }
  const step = (element: HTMLDivElement, at: Spot, [across, down]: readonly [number, number], far: number) => {
    const next = { x: Math.max(0, at.x + across * far), y: Math.max(0, at.y + down * far) }
    setSpot(next)
    reveal(element, pressAt(element, next))
    if (held || MEASURES.has(tool)) handlers.onPointerMove(pressAt(element, next))
  }
  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const element = box.current
    if (!element || event.target !== element || event.ctrlKey || event.metaKey || event.altKey) return
    if (event.key === 'F7') {
      event.preventDefault()
      if (spot) return leave()
      reading.current = true
      return setSpot(middle(element))
    }
    if (WITHOUT.has(tool) && !reading.current) return
    if (event.key === 'Enter' && !spot && frame.get().path?.points.length) return
    const way = WAYS[event.key]
    if (way) step(element, spot ?? middle(element), way, event.shiftKey ? 1 : STEP)
    else if (event.key === 'Enter' || event.key === ' ') enter(element, spot ?? middle(element))
    else if (event.key === 'Escape' && (held || reading.current)) leave()
    else return
    event.preventDefault()
  }
  return { spot, held, onKeyDown, onBlur: () => void (spot && !held && setSpot(null)) }
}

export function Pointer({ spot, held }: { spot: Spot; held: boolean }) {
  const say = useWords()
  return (
    <div className={`pointer ${held ? 'held' : ''}`} style={{ left: spot.x, top: spot.y }}>
      <span role="status" className="unseen">
        {held ? say(['Started. Arrow keys move, Enter ends, Escape cancels.', 'Begonnen. Pfeiltasten bewegen, Enter beendet, Escape bricht ab.']) : say(['Pointer. Arrow keys move, Enter starts.', 'Zeiger. Pfeiltasten bewegen, Enter beginnt.'])}
      </span>
    </div>
  )
}
