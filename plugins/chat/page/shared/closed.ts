import { useEffect, useState } from '@a-cloud/ui'

let rooms: ReadonlySet<string> = new Set()
const heard = new Set<(rooms: ReadonlySet<string>) => void>()

export function closes(told: string): void {
  const next = new Set([...rooms, ...told.split(',').filter(Boolean)])
  if (next.size === rooms.size) return
  rooms = next
  for (const tell of heard) tell(rooms)
}

export function useClosed(): ReadonlySet<string> {
  const [known, setKnown] = useState(rooms)
  useEffect(() => {
    setKnown(rooms)
    heard.add(setKnown)
    return () => void heard.delete(setKnown)
  }, [])
  return known
}
