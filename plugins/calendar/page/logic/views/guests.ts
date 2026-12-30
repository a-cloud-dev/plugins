import { isMe } from '../engine/identity'
import type { Guest } from '../state/editorDraft'
import type { CalendarEnv } from '../state/env'
import type { ViewState } from '../state/viewState'

export function guestsOf(quick: NonNullable<ViewState['quick']>, named: readonly Guest[], { people, myAddresses }: CalendarEnv): Guest[] {
  const picked = people.filter((person) => quick.people.includes(person.id))
  const all: Guest[] = [...picked, ...named, ...(quick.extraGuests ?? [])].filter((guest) => !isMe(myAddresses, guest.email) && !quick.own?.without?.includes(guest.email.toLowerCase()))
  const byAddress = new Map(all.map(({ id, name, email, isGroup, memberOf, alone }) => [email.toLowerCase(), { id, name, email, ...(isGroup ? { isGroup } : {}), ...(memberOf ? { memberOf } : {}), ...(alone ? { alone } : {}) }]))
  return [...byAddress.values()]
}
