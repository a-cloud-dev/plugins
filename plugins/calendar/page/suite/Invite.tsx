import { PeopleField, useState, type ComponentProps } from '@a-cloud/ui'
import { findGuests } from '@/app/data/people'
import { isMe } from '@/app/engine/identity'
import type { Guest } from '@/app/state/editorDraft'
import { useEnv } from '@/app/state/env'
import { isMailAddress } from '@/app/state/named'

type Field = ComponentProps<'PeopleField'>
type Person = Field['value'][number]
type Props = { guests: readonly Guest[]; unclear: readonly string[]; isAsked?: (email: string) => boolean; onChange: (guests: Guest[]) => void }

const MOST_FOUND = 20
const personOf = ({ name, email }: Guest): Person => ({ id: email, title: name || email, ...(name && name !== email ? { description: email } : {}) })

export function Invite({ guests, unclear, isAsked = () => false, onChange }: Props) {
  const { t, myAddresses } = useEnv()
  const [known, setKnown] = useState<ReadonlyMap<string, Guest>>(new Map())
  const [found, setFound] = useState<Field['found']>(undefined)
  const [wrong, setWrong] = useState<readonly Person[]>([])
  const search = async (query: string) => {
    const people = (await findGuests(query).catch(() => [])).filter(({ address }) => !isMe(myAddresses, address) && !isAsked(address)).slice(0, MOST_FOUND)
    const hits = people.map(({ id, name, address }) => ({ id, name, email: address }))
    setKnown((before) => new Map([...before, ...hits.map((guest) => [guest.email, guest] as const)]))
    setFound({ query, people: hits.map(personOf) })
  }
  const change = (chosen: readonly Person[]) => {
    const guestOf = ({ id }: Person) => guests.find(({ email }) => email === id) ?? known.get(id) ?? (isMailAddress(id) ? { id, name: id, email: id } : null)
    setWrong(chosen.filter((person) => guestOf(person) === null).map((person) => ({ ...person, invalid: true })))
    onChange(chosen.flatMap((person) => guestOf(person) ?? []))
  }
  const hint = unclear.map((name) => t('cal.guests.unclear', { name })).join(' ')
  return <PeopleField label={t('cal.guests')} placeholder={t('cal.guests.add')} value={[...guests.map(personOf), ...wrong]} {...(found ? { found } : {})} {...(hint ? { hint: hint.slice(0, 500) } : {})} onSearch={(query) => void search(query)} onChange={change} />
}
