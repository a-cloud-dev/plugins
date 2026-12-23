import { useEffect, useRef, useState } from '@a-cloud/ui'
import { post } from '../generated.ts'
import { newKey, type Act } from '../shared/act.ts'

const PATIENCE_MS = 5000

type Waiting = { room: string; timer: ReturnType<typeof setTimeout> }

export type Leaving = { ids: string[]; remove: (room: string, id: string) => void; undo: (id: string) => void; hurry: () => void }

export function useLeaving(act: Act, view: string): Leaving {
  const [ids, setIds] = useState<string[]>([])
  const waiting = useRef(new Map<string, Waiting>())
  const latest = useRef(act)
  latest.current = act
  const stay = (id: string) => setIds((before) => before.filter((one) => one !== id))
  const go = async (id: string) => {
    const found = waiting.current.get(id)
    if (!found) return
    clearTimeout(found.timer)
    waiting.current.delete(id)
    if (!(await latest.current.run(post(`/c/${found.room}/remove`), { event: id, key: newKey() }))) stay(id)
  }
  const hurry = () => [...waiting.current.keys()].forEach((id) => void go(id))
  useEffect(() => hurry, [view])
  const remove = (room: string, id: string) => {
    if (waiting.current.has(id)) return
    waiting.current.set(id, { room, timer: setTimeout(() => void go(id), PATIENCE_MS) })
    setIds((before) => [...before, id])
  }
  const undo = (id: string) => {
    const found = waiting.current.get(id)
    if (!found) return
    clearTimeout(found.timer)
    waiting.current.delete(id)
    stay(id)
  }
  return { ids, remove, undo, hurry }
}
