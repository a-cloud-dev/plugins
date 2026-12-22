import { useEffect, useEffectEvent } from 'react'

export function useRunWhen(active: boolean, run: () => void): void {
  const fire = useEffectEvent(run)
  useEffect(() => {
    if (active) fire()
  }, [active])
}
