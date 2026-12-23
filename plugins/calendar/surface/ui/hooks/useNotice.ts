import { useEffect, useEffectEvent } from 'react'

export function useNotice<T>(subject: T | null, show: (subject: T) => void): void {
  const run = useEffectEvent(show)
  useEffect(() => {
    if (subject !== null) run(subject)
  }, [subject])
}
