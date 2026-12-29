import { useEffect, useState } from '@a-cloud/ui'
import type { Frame, RoomLine } from '../generated.ts'

type Closed = { rooms: ReadonlySet<string>; state: 'asking' | 'unsure' | 'known' }

let known: Closed = { rooms: new Set(), state: 'asking' }
const heard = new Set<(closed: Closed) => void>()

export function closes(told: readonly string[] | null): void {
  const rooms = new Set([...known.rooms, ...(told ?? [])])
  const state = told !== null ? 'known' : known.state === 'known' ? 'known' : 'unsure'
  if (rooms.size === known.rooms.size && state === known.state) return
  known = { rooms, state }
  for (const tell of heard) tell(known)
}

function useClosed(): Closed {
  const [closed, setClosed] = useState(known)
  useEffect(() => {
    setClosed(known)
    heard.add(setClosed)
    return () => void heard.delete(setClosed)
  }, [])
  return closed
}

export function useOpen({ sealing }: Pick<Frame, 'sealing'>): { state: Closed['state']; isOpen: (room: Pick<RoomLine, 'id' | 'encrypted'>) => boolean } {
  const { rooms, state: told } = useClosed()
  const state = sealing === null ? 'known' : told
  return { state, isOpen: ({ id, encrypted }) => state === 'known' && !encrypted && !rooms.has(id) }
}
