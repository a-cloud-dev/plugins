import { useEffect, useRef, useState } from 'react'
import type { Guest } from '../state/editorDraft'
import { isMailAddress } from '../state/named'
import { findParties } from './people'

const PAUSE_MS = 250
const MOST_ASKED = 49
const NOBODY: Users = new Map()

export type Users = ReadonlyMap<string, string | null>

const isSame = (one: string, other: string) => one.toLowerCase() === other.toLowerCase()

async function userOf({ name, email }: Guest): Promise<string | null> {
  if (isMailAddress(email)) return null
  return (await findParties(name)).find((party) => party.kind === 'user' && isSame(party.address, email))?.id ?? null
}

export function useUsers(all: readonly Guest[]): Users | null {
  const known = useRef(new Map<string, Promise<string | null>>())
  const guests = all.slice(0, MOST_ASKED)
  const asked = guests.map(({ email }) => email).join('\n')
  const [found, setFound] = useState({ asked: '', users: NOBODY })
  const find = (guest: Guest) => {
    const user = known.current.get(guest.email) ?? userOf(guest)
    known.current.set(guest.email, user)
    return user
  }
  useEffect(() => {
    if (asked === '') return
    let isLatest = true
    const keep = (ids: readonly (string | null)[]) => isLatest && setFound({ asked, users: new Map(guests.map(({ email }, index) => [email, ids[index] ?? null])) })
    const timer = setTimeout(() => void Promise.all(guests.map(find)).then(keep, () => known.current.clear()), PAUSE_MS)
    return () => {
      isLatest = false
      clearTimeout(timer)
    }
  }, [asked])
  if (asked === '') return NOBODY
  return found.asked === asked ? found.users : null
}
