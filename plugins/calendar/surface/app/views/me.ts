import { isMe } from '../engine/identity'
import type { Myself } from '../state/editorDraft'
import type { CalendarEnv } from '../state/env'

export function meOf({ people, myAddresses }: CalendarEnv): Myself {
  const me = people.find((person) => isMe(myAddresses, person.email))
  return { addresses: myAddresses, email: me?.email ?? '', name: me?.name ?? '' }
}
