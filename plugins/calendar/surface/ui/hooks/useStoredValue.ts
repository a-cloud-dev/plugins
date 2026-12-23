import { useSyncExternalStore } from 'react'

const values = new Map<string, string>()
const listeners = new Set<() => void>()

function subscribe(listener: () => void): () => void {
  listeners.add(listener)
  return () => listeners.delete(listener)
}

export function writeStored(key: string, value: string): void {
  values.set(key, value)
  listeners.forEach((listener) => listener())
}

export function useStoredValue(key: string, fallback: string): string {
  return useSyncExternalStore(subscribe, () => values.get(key) ?? fallback, () => fallback)
}
