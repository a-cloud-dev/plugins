import { useEffect, useRef, type TouchEvent } from 'react'

const HOLD_MS = 500
const STILL_PX = 10

export function useHold(onHold: () => void) {
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined)
  const from = useRef({ x: 0, y: 0 })
  const isHeld = useRef(false)
  const stop = () => clearTimeout(timer.current)
  useEffect(() => stop, [])
  return {
    onTouchStart: ({ touches }: TouchEvent) => {
      stop()
      isHeld.current = false
      const touch = touches[0]
      if (!touch || touches.length > 1) return
      from.current = { x: touch.clientX, y: touch.clientY }
      timer.current = setTimeout(() => {
        isHeld.current = true
        onHold()
      }, HOLD_MS)
    },
    onTouchMove: ({ touches }: TouchEvent) => {
      const touch = touches[0]
      if (touch && Math.hypot(touch.clientX - from.current.x, touch.clientY - from.current.y) > STILL_PX) stop()
    },
    onTouchEnd: (event: TouchEvent) => {
      stop()
      if (isHeld.current) event.preventDefault()
      isHeld.current = false
    },
    onTouchCancel: stop,
  }
}
