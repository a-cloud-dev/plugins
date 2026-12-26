import { useRef, useState } from '@a-cloud/ui'

export type Send<T> = (next: T, before: T) => unknown

export function inOrder<T>(): (kept: T, next: T, send: Send<T>) => Promise<boolean> {
  let waiting: { next: T; send: Send<T> } | null = null
  let isSending = false
  return async (kept, next, send) => {
    waiting = { next, send }
    if (isSending) return false
    isSending = true
    let before = kept
    while (waiting !== null) {
      const due: { next: T; send: Send<T> } = waiting
      waiting = null
      await due.send(due.next, before)
      before = due.next
    }
    isSending = false
    return true
  }
}

export function useLatest<T>(kept: T, send: Send<T>): [T, (next: T) => Promise<void>] {
  const [shown, setShown] = useState<{ next: T } | null>(null)
  const line = useRef(inOrder<T>())
  const set = async (next: T) => {
    setShown({ next })
    if (await line.current(kept, next, send)) setShown(null)
  }
  return [shown === null ? kept : shown.next, set]
}
