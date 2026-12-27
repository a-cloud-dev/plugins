import { useSyncExternalStore } from 'react'

export class Store<T extends object> {
  private listeners = new Set<() => void>()

  constructor(private value: T) {}

  get = (): T => this.value

  set(part: Partial<T>): void {
    this.value = { ...this.value, ...part }
    for (const listener of this.listeners) listener()
  }

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener)
    return () => void this.listeners.delete(listener)
  }
}

export function useStore<T extends object, Part>(store: Store<T>, pick: (value: T) => Part): Part {
  const now = () => pick(store.get())
  return useSyncExternalStore(store.subscribe, now, now)
}
