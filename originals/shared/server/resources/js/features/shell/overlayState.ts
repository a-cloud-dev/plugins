import { useSyncExternalStore } from 'react'

type Overlay = 'palette' | 'help' | null

let current: Overlay = null
const listeners = new Set<() => void>()

export function openOverlay(next: Overlay): void {
  current = next
  listeners.forEach((listener) => listener())
}

export function useOverlay(): Overlay {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener)
      return () => listeners.delete(listener)
    },
    () => current,
    () => null,
  )
}
