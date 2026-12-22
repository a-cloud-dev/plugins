import { useEffect, useEffectEvent, useState } from 'react'

export type Load<T> = { kind: 'loading' } | { kind: 'error' } | { kind: 'ready'; value: T }

export function useLoad<T>(load: () => Promise<T>, key: string): { state: Load<T>; retry: () => void } {
  const [state, setState] = useState<Load<T>>({ kind: 'loading' })
  const [attempt, setAttempt] = useState(0)
  const start = useEffectEvent(load)
  useEffect(() => {
    let current = true
    start().then(
      (value) => current && setState({ kind: 'ready', value }),
      () => current && setState({ kind: 'error' }),
    )
    return () => {
      current = false
    }
  }, [key, attempt])
  const retry = () => {
    setState({ kind: 'loading' })
    setAttempt(attempt + 1)
  }
  return { state, retry }
}
