import { useEffect, useEffectEvent } from 'react'

export function useLoadOnChange(key: string, load: () => void): void {
  const run = useEffectEvent(load)
  useEffect(() => run(), [key])
}
