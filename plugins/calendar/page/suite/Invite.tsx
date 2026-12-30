import { PeopleField, useRef, useState, type ComponentProps } from '@a-cloud/ui'
import { findGuests, groupMembers } from '@/data/people'
import { isMe } from '@/engine/identity'
import type { Guest } from '@/state/editorDraft'
import { useEnv } from '@/state/env'
import { isMailAddress } from '@/state/named'
import { withGroup, withoutGroups } from '@/state/groups'

type Field = ComponentProps<'PeopleField'>
type Person = Field['value'][number]
type Props = { guests: readonly Guest[]; unclear: readonly string[]; listed?: readonly Guest[]; taken?: number; isAsked?: (email: string) => boolean; onChange: (guests: Guest[]) => void }

const MOST_FOUND = 20
const MOST_GUESTS = 99
const personOf = ({ name, email, isGroup }: Guest): Person => ({ id: email, title: name || email, ...(!isGroup && name && name !== email ? { description: email } : {}) })

export function Invite({ guests, unclear, listed = [], taken = listed.length + guests.length, isAsked = () => false, onChange }: Props) {
  const { t, myAddresses } = useEnv()
  const [known, setKnown] = useState<ReadonlyMap<string, Guest>>(new Map())
  const [found, setFound] = useState<Field['found']>(undefined)
  const [wrong, setWrong] = useState<readonly Person[]>([])
  const [trouble, setTrouble] = useState('')
  const latest = useRef({ guests, listed, onChange, isAsked, taken })
  latest.current = { guests, listed, onChange, isAsked, taken }
  const search = async (query: string) => {
    const people = (await findGuests(query).catch(() => [])).filter(({ address }) => !isMe(myAddresses, address) && !isAsked(address)).slice(0, MOST_FOUND)
    const hits = people.map(({ id, name, address, kind }) => ({ id, name, email: address, ...(kind === 'group' ? { isGroup: true } : {}) }))
    setKnown((before) => new Map([...before, ...hits.map((guest) => [guest.email, guest] as const)]))
    setFound({ query, people: people.map(({ name, address, count }) => (count === undefined ? personOf({ id: address, name, email: address }) : { id: address, title: name, description: t(count === 1 ? 'cal.guests.group.one' : 'cal.guests.group', { n: count }) })) })
  }
  const bring = async (group: Guest) => {
    const members = await groupMembers(group.id).catch(() => null)
    if (members === null) return setTrouble(t('cal.toast.failed'))
    const now = latest.current
    const list = [...now.listed, ...now.guests]
    const added = withGroup(list, group, members.map(({ id, name, address }) => ({ id, name, email: address })), (email) => isMe(myAddresses, email))
    if (now.taken + added.length - list.length > MOST_GUESTS) return setTrouble(t('cal.guests.group.large', { name: group.name }))
    now.onChange(added)
  }
  const change = (chosen: readonly Person[]) => {
    const guestOf = ({ id }: Person) => guests.find(({ email }) => email === id) ?? known.get(id) ?? (isMailAddress(id) ? { id, name: id, email: id } : null)
    setWrong(chosen.filter((person) => guestOf(person) === null).map((person) => ({ ...person, invalid: true })))
    setTrouble('')
    const next = chosen.flatMap((person) => guestOf(person) ?? [])
    const added = next.filter((guest) => guest.isGroup === true && !guests.some(({ email }) => email === guest.email))
    const removed = guests.filter((guest) => guest.isGroup === true && !next.includes(guest))
    const kept = withoutGroups(next.filter((guest) => !added.includes(guest)), removed)
    if (added.length === 0 || kept.length !== guests.length) onChange(kept)
    added.forEach((group) => void bring(group))
  }
  const hint = [trouble, ...unclear.map((name) => t('cal.guests.unclear', { name }))].filter(Boolean).join(' ')
  return <PeopleField label={t('cal.guests')} placeholder={t('cal.guests.add')} value={[...guests.map(personOf), ...wrong]} {...(found ? { found } : {})} {...(hint ? { hint: hint.slice(0, 500) } : {})} onSearch={(query) => void search(query)} onChange={change} />
}
