import type { SurfaceArea } from '@a-cloud/ui/surface'
import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react'
import type { MessageView, SealedRoom } from '../../page/generated.ts'
import type { DeskData, Link, TalkData } from '../talk/link.ts'
import { guardedCall, sealedCall, type Draft } from './calls.ts'
import { eventsOf, readable, type Mark } from './content.ts'
import { bindsSeen } from './begun.ts'
import { SealedDesk } from './desk.ts'
import type { Gate } from './gate.ts'
import { START, type Event, type Hall, type State } from './state.ts'
import type { Opened } from './keys.ts'
import type { Partner } from './memory.ts'
import { browserName } from './label.ts'
import { patiently } from './patience.ts'
import type { Verdict } from './gate.ts'
import type { SurfaceStore } from './shelf.ts'
import { withArrivals } from './tidings.ts'
import { useDraft, useGate } from './useGate.ts'

const SOON_MS = 2_000
const SOMETIMES_MS = 20_000
const QUIET_MS = 4_000
const NONE: State = { ...START, stage: 'broken', why: 'library' }

export type Sealed = { state: State; desk: SealedDesk | null; store: SurfaceStore; hall: Hall | null; marks: ReadonlyMap<string, Mark>; opens: ReadonlyMap<string, string>; stale: ReadonlySet<string>; draft: Draft | null; holds: () => Promise<void>; me: string; gate: Gate; verdict: Verdict | 'asking'; waves: () => void; away: boolean }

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

const keepersIn = (people: string): Partner[] => {
  const all: SealedRoom['people'] = JSON.parse(people)
  return all.map(({ id, name }) => ({ person: id, name }))
}

type Asked = { upload: Link['upload']; surface: SurfaceArea<DeskData>; call: Link['call']; me: string | null; doesAsk: boolean; away: boolean; data: TalkData | null; isRoom: boolean; t: Link['t']; tell: Link['tell'] }

export function useSealed({ surface, call, upload, me, doesAsk, away, data, isRoom, t, tell }: Asked): { data: TalkData | null; call: Link['call']; upload: Link['upload']; sealed: Sealed } {
  const { store, desk, state } = useDesk(surface, call, away ? null : (data?.sealed?.me ?? me))
  const room = data?.encrypted === true ? data.sealed : null
  const people = JSON.stringify(room?.people ?? [])
  const hall = useMemo<Hall | null>(() => (room ? { me: room.me, room: room.room, people: keepersIn(people) } : null), [room?.room, people])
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
    if (isOn && desk && hall) bindsSeen(desk.memory, hall).catch(() => undefined)
  }, [isOn, desk, hall])
  useEffect(() => {
    if (isOn && desk && hall && state.stage === 'ready') desk.enters(hall).catch(() => undefined)
  }, [isOn, desk, hall, state.stage === 'ready'])
  useEffect(() => {
    if (isOn && state.device !== '') tell('station', state.device)
  }, [isOn, state.device])
  useEffect(() => {
    desk?.beforeSignOut({ saved: t('sealed.signOut.saved'), unsaved: t('sealed.signOut.unsaved') }).catch(() => undefined)
  }, [desk, state.stage, state.isSaved, state.device])
  useFresh(desk, state, isOn)
  const { gate, verdict, waves } = useGate(store, data, tell, doesAsk)
  const isSure = state.stage === 'ready' && state.doubt === null && state.asked === hall?.room
  const before = useDraft(store, data, isSure && state.people.every((one) => one.person === hall?.me || (one.hasIdentity && !one.isOther)))
  const count = useOpened(desk, state, isOn ? hall : null, data?.messages ?? [])
  const read = useMemo(() => (data && room ? readable(data.messages, openedAll) : null), [data, count])
  const canWrite = room?.can_write === true && isSure && before !== null
  const isShut = data !== null && !data.encrypted && (verdict === 'closed' || verdict === 'unsure')
  const shown = useMemo(() => {
    if (data && room && read) return { ...data, messages: withArrivals(read.messages, state.arrivals, room), canSend: canWrite, canBegin: canWrite, draft: before?.draft?.text ?? '' }
    return data && (isShut || data.encrypted) ? { ...data, canSend: false, canBegin: false } : data
  }, [data, read, canWrite, state.arrivals, before, isShut])
  const marks = read?.marks ?? new Map<string, Mark>()
  const opens = read?.opens ?? new Map<string, string>()
  const stale = read?.stale ?? new Set<string>()
  const holds = before?.holds ?? (async () => undefined)
  const sealed = { state, desk, store, hall, marks, opens, stale, draft: before?.draft ?? null, holds, me: data?.sealed?.me ?? me ?? '', gate, verdict, waves, away }
  if (data?.encrypted) return { data: shown, call: sealedCall({ call, desk, store, data, hall, t }), upload, sealed }
  const guardedUpload: Link['upload'] = async (name, file) => {
    if (data && !(await gate.lets(data.room))) throw new Error('closed')
    return upload(name, file)
  }
  return { data: shown, call: guardedCall(call, gate, t), upload: guardedUpload, sealed }
}
