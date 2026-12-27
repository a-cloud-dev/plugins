import { useEffect, useState } from '@a-cloud/ui'

const MINUTE_MS = 60_000
const LOOK_MS = 10_000

const minuteOf = (at: number) => Math.floor(at / MINUTE_MS)

export const waitFrom = (at: number): number => Math.min(LOOK_MS, MINUTE_MS - (at % MINUTE_MS) + 20)

export function useMinute(): number {
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout>
    const look = () => {
      const at = Date.now()
      setNow((shown) => (minuteOf(shown) === minuteOf(at) ? shown : at))
      timer = setTimeout(look, waitFrom(at))
    }
    timer = setTimeout(look, waitFrom(Date.now()))
    return () => clearTimeout(timer)
  }, [])
  return now
}
