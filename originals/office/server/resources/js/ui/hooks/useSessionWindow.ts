import { useEffect, useState, useSyncExternalStore } from 'react'
import type { EngineSession } from '@/ui/editor/engine/session'

export function useSessionWindow<T, E>(session: EngineSession, query: object, guard: (value: unknown) => value is T, empty: E, keepStale = false): T | E {
  const key = JSON.stringify(query)
  const cached = useSyncExternalStore(
    session.subscribe,
    () => session.lastWindow(JSON.parse(key)),
    () => null,
  )
  const [first, setFirst] = useState<unknown>(null)
  useEffect(() => {
    let live = true
    void session.window(JSON.parse(key)).then((answer) => {
      if (live) setFirst(answer)
    })
    return () => {
      live = false
    }
  }, [session, key])
  const [last, setLast] = useState<T | null>(null)
  const found = cached ?? first
  if (guard(found)) {
    if (keepStale && found !== last) setLast(found)
    return found
  }
  return keepStale && last !== null ? last : empty
}
