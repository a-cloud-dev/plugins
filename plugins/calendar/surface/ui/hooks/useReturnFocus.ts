import { useRef, useState } from 'react'

const FALLBACK = 'main'

const focused = (): HTMLElement | null => (document.activeElement instanceof HTMLElement && document.activeElement !== document.body ? document.activeElement : null)

const isInside = (container: EventTarget | null, element: HTMLElement): boolean => container instanceof HTMLElement && container.contains(element)

export function useReturnFocus(): { remember: (event: Event) => void; restore: (event: Event) => void } {
  const [opener] = useState(focused)
  const previous = useRef<HTMLElement | null>(null)
  return {
    remember: (event) => {
      const now = focused()
      previous.current = now && !isInside(event.target, now) ? now : opener
    },
    restore: (event) => {
      const wanted = previous.current
      previous.current = null
      const target = wanted?.isConnected ? wanted : document.querySelector<HTMLElement>(FALLBACK)
      if (!target) return
      event.preventDefault()
      target.focus({ preventScroll: true })
    },
  }
}
