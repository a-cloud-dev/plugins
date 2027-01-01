import { useSyncExternalStore } from 'react'

export class Store<Value> {
  private readonly listeners = new Set<() => void>()
  private value: Value

  constructor(value: Value) {
    this.value = value
  }

  readonly get = (): Value => this.value

  readonly set = (value: Value): void => {
    if (Object.is(value, this.value)) return
    this.value = value
    for (const listener of this.listeners) listener()
  }

  readonly change = (part: Partial<Value>): void => this.set({ ...this.value, ...part })

  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener)
    return () => this.listeners.delete(listener)
  }
}

export const useStore = <Value>(store: Store<Value>): Value => useSyncExternalStore(store.subscribe, store.get)
