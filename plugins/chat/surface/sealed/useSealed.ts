import type { SurfaceArea } from '@a-cloud/ui/surface'
import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react'
import type { MessageView } from '../../page/generated.ts'
import type { DeskData, Link, TalkData } from '../talk/link.ts'
import { draftAt, guardedCall, sealedCall, type Draft } from './calls.ts'
import { eventsOf, readable, type Mark } from './content.ts'
import { SealedDesk, type Event, type Hall, type State } from './desk.ts'
import type { Opened } from './keys.ts'
import { browserName } from './label.ts'
import { patiently } from './patience.ts'
import { remembered } from './remembering.ts'
import { kept, type SurfaceStore } from './shelf.ts'
import { withArrivals } from './tidings.ts'

const SOON_MS = 2_000
const SOMETIMES_MS = 20_000
const QUIET_MS = 4_000
const NONE: State = { stage: 'broken', why: 'library', isSaved: true, pairing: null, people: [], arrivals: [], heard: 0, device: '' }

export type Sealed = { state: State; desk: SealedDesk | null; store: SurfaceStore; hall: Hall | null; marks: ReadonlyMap<string, Mark>; opens: ReadonlyMap<string, string>; draft: Draft | null; isBetrayed: boolean }

const openedAll = new Map<string, Opened | string>()

const idsOf = ({ id, change }: MessageView): string[] => (change ? [id, change.id] : [id])
const isOpened = (id: string): boolean => typeof openedAll.get(id) === 'object'

function useDesk(surface: SurfaceArea<DeskData>, call: Link['call'], me: string | null) {
  const { store } = surface
  const desk = useMemo(() => (me ? new SealedDesk({ store, ask: call, assets: surface.assets, label: browserName(navigator.userAgent) }, me) : null), [me])
  const state = useSyncExternalStore(desk?.listen ?? (() => () => undefined), () => desk?.state ?? NONE)
  return { store, desk, state }
}

function useFresh(desk: SealedDesk | null, state: State, isOn: boolean): void {
  const isWaitedFor = state.pairing !== null || state.stage === 'stranger'
  useEffect(() => {
    if (!isOn || desk === null || state.stage === 'opening') return
    const look = () => (document.hidden ? undefined : void desk.refresh())
    let timer: ReturnType<typeof setTimeout>
    const goesOn = () => {
      timer = setTimeout(() => {
        look()
        goesOn()
      }, desk.isWaitedFor ? SOON_MS : SOMETIMES_MS)
    }
    goesOn()
    document.addEventListener('visibilitychange', look)
    return () => {
      clearTimeout(timer)
      document.removeEventListener('visibilitychange', look)
    }
  }, [desk, isOn, isWaitedFor, state.stage === 'opening'])
}

function useOpened(desk: SealedDesk | null, state: State, hall: Hall | null, messages: MessageView[]) {
  const [count, setCount] = useState(0)
  const closed = hall === null ? [] : messages.filter((message) => message.sealed !== null && !idsOf(message).every(isOpened))
  const wanted = closed.flatMap(idsOf).join()
  const isReady = state.stage === 'ready'
  useEffect(() => {
    if (desk === null || hall === null || !isReady || wanted === '') return
    let isGone = false
    const events = closed.flatMap((message): Event[] => eventsOf(message, hall.room))
    const open = async () => {
      if (closed.some((message) => !idsOf(message).every((id) => openedAll.has(id)))) await desk.refresh()
      const found = await desk.opens(hall.room, events)
      for (const [event, opened] of found) openedAll.set(event.slice(1), opened)
      if (found.size > 0) setCount((before) => before + 1)
    }
    void patiently(open, () => isGone)
    return () => {
      isGone = true
    }
  }, [desk, hall?.room, isReady, wanted, state.heard])
  return count
}

function useKept(store: SurfaceStore, data: TalkData | null, isWriting: boolean) {
  const [kind, setKept] = useState<{ room: string; draft: Draft | null; isBetrayed: boolean } | null>(null)
  const room = data?.room ?? ''
  useEffect(() => {
    setKept(null)
    if (data === null || data.kind !== 'direct') return
    const read = async () => {
      if (data.encrypted) return { room, draft: await kept<Draft>(store, draftAt(room)), isBetrayed: false }
      return { room, draft: null, isBetrayed: await remembered(store, room) }
    }
    read().then(setKept, () => setKept({ room, draft: null, isBetrayed: false }))
  }, [store, room, data?.encrypted, isWriting])
  return kind?.room === room ? kind : null
}

type Asked = { surface: SurfaceArea<DeskData>; call: Link['call']; me: string | null; data: TalkData | null; isRoom: boolean; t: Link['t']; tell: Link['tell'] }

export function useSealed({ surface, call, me, data, isRoom, t, tell }: Asked): { data: TalkData | null; call: Link['call']; sealed: Sealed } {
  const { store, desk, state } = useDesk(surface, call, data?.sealed?.me ?? me)
  const room = data?.encrypted === true ? data.sealed : null
  const people = room?.people.map((one) => one.id).join() ?? ''
  const hall = useMemo<Hall | null>(() => (room ? { me: room.me, room: room.room, people: people.split(',') } : null), [room?.room, people])
  const isOn = isRoom && hall !== null
  const begun = useRef<SealedDesk | null>(null)
  const begin = () => {
    if (desk === null || begun.current === desk) return
    begun.current = desk
    void desk.begin()
  }
  useEffect(() => {
    if (isOn) begin()
  }, [isOn, desk])
  useEffect(() => {
    if (!isRoom || desk === null) return
    const timer = setTimeout(() => void desk.isKnown().then((isKnown) => (isKnown ? undefined : begin()), () => undefined), QUIET_MS)
    return () => clearTimeout(timer)
  }, [isRoom, desk])
  useEffect(() => {
    if (isOn && desk && hall && state.stage === 'ready') desk.enters(hall).catch(() => undefined)
  }, [isOn, desk, hall, state.stage === 'ready'])
  useEffect(() => {
    if (isOn && state.device !== '') tell('station', state.device)
  }, [isOn, state.device])
  useEffect(() => {
    desk?.beforeSignOut(t('sealed.beforeSignOut')).catch(() => undefined)
  }, [desk, state.stage, state.isSaved, state.device])
  useFresh(desk, state, isOn)
  const before = useKept(store, data, state.stage === 'ready' && state.people.every((one) => one.person === hall?.me || (one.hasIdentity && !one.isOther)))
  const count = useOpened(desk, state, isOn ? hall : null, data?.messages ?? [])
  const read = useMemo(() => (data && room ? readable(data.messages, openedAll) : null), [data, count])
  const canWrite = room?.can_write === true && state.stage === 'ready' && before !== null
  const shown = useMemo(() => (data && room && read ? { ...data, messages: withArrivals(read.messages, state.arrivals, room), canSend: canWrite, canBegin: canWrite, draft: before?.draft?.text ?? '' } : data), [data, read, canWrite, state.arrivals, before])
  const marks = read?.marks ?? new Map<string, Mark>()
  const opens = read?.opens ?? new Map<string, string>()
  const sealed = { state, desk, store, hall, marks, opens, draft: before?.draft ?? null, isBetrayed: before?.isBetrayed === true }
  if (data && (room || data.encrypted || sealed.isBetrayed)) return { data: shown, call: sealedCall({ call, desk, store, data, hall, t }), sealed }
  const isUnsure = data?.kind === 'direct' && before === null
  return { data: shown, call: isUnsure ? guardedCall(call, store, data.room, t) : call, sealed }
}
