import { isMe } from '../engine/identity'
import type { QuickParse } from '../nlp/parse'
import type { Guest } from '../state/editorDraft'
import type { CalendarEnv } from '../state/env'
import type { ViewState } from '../state/viewState'

export function guestsOf(quick: NonNullable<ViewState['quick']>, parsed: QuickParse | null, { people, myAddresses }: CalendarEnv): Guest[] {
  const names = parsed?.participants.map((name) => name.toLowerCase()) ?? []
  const named = people.filter((person) => quick.people.includes(person.id) || names.includes(person.name.split(' ')[0]?.toLowerCase() ?? ''))
  const all = [...named, ...(quick.extraGuests ?? [])].filter((guest) => !isMe(myAddresses, guest.email))
  const byAddress = new Map(all.map(({ id, name, email }) => [email.toLowerCase(), { id, name, email }]))
  return [...byAddress.values()]
}
