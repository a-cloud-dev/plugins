import { useEffect, useState } from '@a-cloud/ui'

const MINUTE_MS = 60_000

export function useMinute(): number {
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => {
    const timer = setTimeout(() => setNow(Date.now()), MINUTE_MS - (now % MINUTE_MS) + 20)
    return () => clearTimeout(timer)
  }, [now])
  return now
}
