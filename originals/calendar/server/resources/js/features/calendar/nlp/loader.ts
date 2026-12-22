import { useSyncExternalStore } from 'react'

export type ParserModule = typeof import('./parse')

let loaded: ParserModule | null = null
let requested = false
const listeners = new Set<() => void>()

export function loadParser(): void {
  if (requested) return
  requested = true
  void import('./parse').then((module) => {
    loaded = module
    listeners.forEach((listener) => listener())
  })
}

export function useParser(): ParserModule | null {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener)
      return () => listeners.delete(listener)
    },
    () => loaded,
    () => null,
  )
}
