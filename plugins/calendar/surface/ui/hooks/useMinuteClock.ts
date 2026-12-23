import { useEffect, useState } from 'react'
import { later } from '../timers'

const MINUTE_MS = 60_000

export function untilNextMinute(now: number): number {
  return MINUTE_MS - (now % MINUTE_MS)
}

export function useMinuteClock(): number {
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => {
    let cancel: () => void = () => undefined
    const tick = () => {
      cancel()
      const at = Date.now()
      setNow(at)
      cancel = later(tick, untilNextMinute(at))
    }
    const wake = () => {
      if (document.visibilityState === 'visible') tick()
    }
    cancel = later(tick, untilNextMinute(Date.now()))
    document.addEventListener('visibilitychange', wake)
    return () => {
      cancel()
      document.removeEventListener('visibilitychange', wake)
    }
  }, [])
  return now
}
