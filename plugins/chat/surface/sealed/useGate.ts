import type { SurfaceStore } from '@a-cloud/ui/surface'
import { useCallback, useEffect, useMemo, useState } from 'react'
import type { Link, TalkData } from '../talk/link.ts'
import { draftAt, type Draft } from './calls.ts'
import { Gate, type Verdict } from './gate.ts'
import { Memory } from './memory.ts'
import { patiently } from './patience.ts'
import { keep, kept } from './shelf.ts'

export function useGate(store: SurfaceStore, data: TalkData | null, tell: Link['tell'], doesAsk: boolean) {
  const gate = useMemo(() => new Gate(new Memory(store), (rooms) => tell('closed', rooms?.join() ?? null), doesAsk), [store, doesAsk])
  const [, setCount] = useState(0)
  const [read, setRead] = useState<string | null>(null)
  const again = () => setCount((before) => before + 1)
  const room = data?.room ?? ''
  const isSealed = data?.encrypted === true
  useEffect(() => {
    let isGone = false
    const reads = async () => {
      const isRead = await (isSealed ? gate.saw(room).then(() => true) : gate.reads())
      if (isGone) return
      setRead(room)
      again()
      if (!isRead) throw new Error('unavailable')
    }
    void patiently(reads, () => isGone)
    return () => {
      isGone = true
    }
  }, [gate, room, isSealed])
  const waves = useCallback(() => {
    gate.waves(room)
    again()
  }, [gate, room])
  const verdict: Verdict | 'asking' = data === null || isSealed ? 'open' : read === room ? gate.verdict(room) : 'asking'
  return { gate, verdict, waves }
}

export function useDraft(store: SurfaceStore, data: TalkData | null, isWriting: boolean): { draft: Draft | null; holds: () => Promise<void> } | null {
  const [found, setFound] = useState<{ room: string; draft: Draft | null } | null>(null)
  const room = data?.encrypted === true ? data.room : ''
  useEffect(() => {
    setFound(null)
    if (room === '') return
    kept<Draft>(store, draftAt(room)).then((draft) => setFound({ room, draft }), () => setFound({ room, draft: null }))
  }, [store, room, isWriting])
  if (found?.room !== room) return null
  const holds = async () => {
    if (!found.draft) return
    const draft = { ...found.draft, goesUntil: 0 }
    await keep(store, draftAt(room), draft)
    setFound({ room, draft })
  }
  return { draft: found.draft, holds }
}
