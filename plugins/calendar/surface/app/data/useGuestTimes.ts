import { useEffect, useRef, useState } from 'react'
import type { EditorDraft, Guest } from '../state/editorDraft'
import { isMailAddress } from '../state/named'
import { useEnv } from '../state/env'
import { guestTime, slotOf, type GuestTime } from '../state/guestTimes'
import { findParties, loadBusy } from './people'

const PAUSE_MS = 250
const MOST_ASKED = 49

export type GuestTimes = ReadonlyMap<string, GuestTime>

const NOTHING: GuestTimes = new Map()
const isSame = (one: string, other: string) => one.toLowerCase() === other.toLowerCase()

async function personOf({ name, email }: Guest): Promise<string | null> {
  if (isMailAddress(email)) return null
  return (await findParties(name)).find((party) => party.kind === 'user' && isSame(party.address, email))?.id ?? null
}

export function useGuestTimes(draft: EditorDraft, base: EditorDraft | null): GuestTimes {
  const { displayZone } = useEnv()
  const [times, setTimes] = useState(NOTHING)
  const known = useRef(new Map<string, Promise<string | null>>())
  const slot = slotOf(draft, displayZone)
  const own = base?.occurrenceId ? slotOf(base, displayZone) : null
  const guests = draft.guests.slice(0, MOST_ASKED)
  const asked = JSON.stringify([slot, guests.map(({ email }) => email)])
  const find = (guest: Guest) => {
    const found = known.current.get(guest.email) ?? personOf(guest)
    known.current.set(guest.email, found)
    return found
  }
  const load = async (at: NonNullable<typeof slot>): Promise<GuestTimes> => {
    const ids = await Promise.all(guests.map(find))
    const span = { fromMs: Math.min(at.fromMs, own?.fromMs ?? at.fromMs), toMs: Math.max(at.toMs, own?.toMs ?? at.toMs) }
    const busy = await loadBusy(ids.filter((id) => id !== null), [span])
    return new Map(guests.flatMap((guest, index): Array<[string, GuestTime]> => {
      const id = ids[index]
      const isInvited = base?.guests.some(({ email }) => isSame(email, guest.email)) ?? false
      const time = isMailAddress(guest.email) ? null : id ? guestTime(busy.get(id), at, isInvited ? own : null) : null
      return time ? [[guest.email, time]] : []
    }))
  }
  useEffect(() => {
    setTimes(NOTHING)
    if (!slot || slot.toMs <= slot.fromMs || guests.length === 0) return
    let isLatest = true
    const timer = setTimeout(() => {
      load(slot).then((found) => isLatest && setTimes(found), () => known.current.clear())
    }, PAUSE_MS)
    return () => {
      isLatest = false
      clearTimeout(timer)
    }
  }, [asked])
  return times
}
