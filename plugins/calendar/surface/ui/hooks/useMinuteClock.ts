import { useEffect, useState } from 'react'
import { later } from '../timers'

const TICK_MS = 20_000

export function useMinuteClock(): number {
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => {
    let cancel: () => void = () => undefined
    const tick = () => {
      setNow(Date.now())
      cancel = later(tick, TICK_MS)
    }
    cancel = later(tick, TICK_MS)
    return () => cancel()
  }, [])
  return now
}
