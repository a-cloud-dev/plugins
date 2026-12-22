import { useEffect, useEffectEvent } from 'react'

export function useSubscription(subscribe: (notify: () => void) => () => void, onChange: () => void, enabled = true): void {
  const changed = useEffectEvent(onChange)
  const open = useEffectEvent(subscribe)
  useEffect(() => {
    if (!enabled) return
    return open(() => changed())
  }, [enabled])
}
