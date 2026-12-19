import { useSyncExternalStore } from 'react'

export type CreateRequest = { project: number | null; parent: number | null; sprint: number | null; status: number | null; summary?: string; description?: string } | null

let current: CreateRequest = null
const listeners = new Set<() => void>()

function publish(next: CreateRequest): void {
  current = next
  listeners.forEach((listener) => listener())
}

export function openCreate(options: Partial<NonNullable<CreateRequest>> = {}): void {
  publish({ project: null, parent: null, sprint: null, status: null, ...options })
}

export function closeCreate(): void {
  publish(null)
}

export function useCreateRequest(): CreateRequest {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener)
      return () => listeners.delete(listener)
    },
    () => current,
    () => null,
  )
}
