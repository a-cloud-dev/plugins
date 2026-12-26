import { useRef, type TouchEvent } from 'react'
import { swiped, type Touched } from '../state/swipe'

type Swiping = { onTouchStart: (event: TouchEvent<HTMLElement>) => void; onTouchEnd: (event: TouchEvent<HTMLElement>) => void }

const touchOf = ({ changedTouches, timeStamp }: TouchEvent<HTMLElement>): Touched => ({ x: changedTouches[0]?.clientX ?? 0, y: changedTouches[0]?.clientY ?? 0, at: timeStamp })

export function useSwipe(isOn: boolean, onStep: (direction: 1 | -1) => void): Swiping {
  const from = useRef<Touched | null>(null)
  return {
    onTouchStart: (event) => {
      const isInside = event.target instanceof Node && event.currentTarget.contains(event.target)
      from.current = isOn && isInside && event.touches.length === 1 ? touchOf(event) : null
    },
    onTouchEnd: (event) => {
      const direction = from.current && swiped(from.current, touchOf(event))
      from.current = null
      if (direction) onStep(direction)
    },
  }
}
