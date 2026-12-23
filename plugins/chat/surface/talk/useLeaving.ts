import { useEffect, useRef, useState } from 'react'
import { useLink } from './context.ts'
import { newKey, type MessageView } from './link.ts'

const PATIENCE_MS = 5000

type Waiting = { timer: ReturnType<typeof setTimeout>; go: () => void }

export function useLeaving() {
  const { call, tell } = useLink()
  const [leaving, setLeaving] = useState<string[]>([])
  const waiting = useRef(new Map<string, Waiting>())
  const stay = (id: string) => setLeaving((before) => before.filter((one) => one !== id))
  const goAll = () => [...waiting.current.values()].forEach((one) => one.go())
  useEffect(() => {
    addEventListener('pagehide', goAll)
    return () => {
      removeEventListener('pagehide', goAll)
      goAll()
    }
  }, [])
  const remove = ({ id, room }: MessageView) => {
    if (waiting.current.has(id)) return
    const go = () => {
      clearTimeout(waiting.current.get(id)?.timer)
      waiting.current.delete(id)
      void call(`/c/${room}/remove`, { event: id, key: newKey() }).then(({ ok, reason }) => {
        if (ok) return
        stay(id)
        tell('say', reason)
      })
    }
    waiting.current.set(id, { go, timer: setTimeout(go, PATIENCE_MS) })
    setLeaving((before) => [...before, id])
  }
  const undo = (id: string) => {
    clearTimeout(waiting.current.get(id)?.timer)
    waiting.current.delete(id)
    stay(id)
  }
  return { leaving, remove, undo }
}
