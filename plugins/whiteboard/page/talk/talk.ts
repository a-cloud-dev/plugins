import { useAct, useEffect, useState, type Act, type Doc, type Json, type useSurface } from '@a-cloud/ui'
import type { Shown, Spot } from '../generated.ts'

type Offer = { message: string; take: () => void }
type Surface = ReturnType<typeof useSurface>
export type Talk = {
  act: Act
  isOpen: boolean
  thread: number | null
  spot: Spot | null
  drafts: Record<string, Doc>
  undo: (() => void) | null
  offer: (message: string, take: () => void) => void
  keep: (id: string, doc: Doc | null) => void
  show: (thread: number | null) => void
  begin: (spot: Spot | null) => void
  toggle: () => void
  close: () => void
}

const numberOf = (value: Json | undefined): number => (typeof value === 'number' && Number.isFinite(value) ? value : 0)
export const spotOf = (data: { [key: string]: Json }): Spot => ({ x: numberOf(data.x), y: numberOf(data.y), thing: typeof data.thing === 'string' ? data.thing : null, across: numberOf(data.across), down: numberOf(data.down) })

const isDoc = (body: unknown): body is Doc => typeof body === 'object' && body !== null && 'type' in body && body.type === 'doc'
export const docOf = (body: unknown): Doc | undefined => (isDoc(body) ? body : undefined)

export function pinsOf(remarks: readonly Shown[], thread: number | null) {
  return remarks
    .filter(({ id, parent, done }) => parent === null && (!done || id === thread))
    .map(({ id, author, spot }) => ({ id, author, ...spot, count: remarks.filter((one) => one.parent === id).length }))
}

export function useTalk({ remarks, linked, surface, isReady }: { remarks: readonly Shown[]; linked: number | null; surface: Surface; isReady: boolean }): Talk {
  const act = useAct()
  const [isOpen, setOpen] = useState(linked !== null)
  const [thread, setThread] = useState(linked)
  const [spot, setSpot] = useState<Spot | null>(null)
  const [drafts, setDrafts] = useState<Record<string, Doc>>({})
  const [offered, setOffered] = useState<Offer | null>(null)
  useEffect(() => {
    if (isReady) surface.send('pins', { pins: pinsOf(remarks, thread), thread: isOpen ? thread : null, spot: isOpen ? spot : null })
  }, [isReady, remarks, thread, spot, isOpen])
  useEffect(() => {
    if (linked === null) return
    setThread(linked)
    setOpen(true)
  }, [linked])
  useEffect(() => {
    if (isReady && linked !== null) surface.send('goto', linked)
  }, [isReady, linked])
  return {
    act,
    isOpen,
    thread,
    spot,
    drafts,
    undo: offered !== null && offered.message === act.message ? offered.take : null,
    offer: (message, take) => {
      act.say(message)
      setOffered({ message, take })
    },
    keep: (id, doc) => setDrafts(({ [id]: _, ...rest }) => (doc === null ? rest : { ...rest, [id]: doc })),
    show: (next) => {
      setThread(next)
      setSpot(null)
      setOpen(true)
    },
    begin: (next) => {
      setThread(null)
      setSpot(next)
      setOpen(true)
    },
    toggle: () => setOpen((held) => !held),
    close: () => {
      setOpen(false)
      setSpot(null)
      surface.focus()
    },
  }
}
