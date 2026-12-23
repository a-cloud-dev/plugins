import { useEffect, type RefObject } from 'react'

export function useTouchLock(ref: RefObject<HTMLElement | null>, locked: RefObject<boolean>, tapped: RefObject<boolean>): void {
  useEffect(() => {
    const element = ref.current
    if (!element) return
    const block = (event: TouchEvent) => {
      if (locked.current && event.cancelable) event.preventDefault()
    }
    const swallowMouse = (event: TouchEvent) => {
      if (tapped.current && event.cancelable) event.preventDefault()
      tapped.current = false
    }
    element.addEventListener('touchmove', block, { passive: false })
    element.addEventListener('touchend', swallowMouse, { passive: false })
    return () => {
      element.removeEventListener('touchmove', block)
      element.removeEventListener('touchend', swallowMouse)
    }
  }, [ref, locked, tapped])
}
