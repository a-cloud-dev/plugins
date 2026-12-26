import { useEffect, useRef, useState } from '@a-cloud/ui'
import { post } from '../generated.ts'
import { newKey, type Act } from '../shared/act.ts'

const PATIENCE_MS = 5000

type Waiting = { room: string; gone: Promise<boolean>; timer: ReturnType<typeof setTimeout> }

export type Leaving = { ids: string[]; remove: (room: string, id: string) => void; undo: (id: string) => void }

export function useLeaving(act: Act, view: string): Leaving {
  const [ids, setIds] = useState<string[]>([])
  const waiting = useRef(new Map<string, Waiting>())
  const settle = (id: string) => {
    clearTimeout(waiting.current.get(id)?.timer)
    waiting.current.delete(id)
    setIds((before) => before.filter((one) => one !== id))
  }
  useEffect(() => () => [...waiting.current.keys()].forEach(settle), [view])
  const remove = (room: string, id: string) => {
    if (waiting.current.has(id)) return
    setIds((before) => [...before, id])
    const gone = act.run(post(`/c/${room}/remove`), { event: id, key: newKey() })
    waiting.current.set(id, { room, gone, timer: setTimeout(() => settle(id), PATIENCE_MS) })
    void gone.then((ok) => (ok ? undefined : settle(id)))
  }
  const undo = async (id: string) => {
    const found = waiting.current.get(id)
    if (!found) return
    clearTimeout(found.timer)
    if (await found.gone) await act.run(post(`/c/${found.room}/restore`), { event: id })
    settle(id)
  }
  return { ids, remove, undo: (id) => void undo(id) }
}
