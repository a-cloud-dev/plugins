import type { Guest } from './editorDraft'

const lower = ({ email }: Guest) => email.toLowerCase()

export function withGroup(guests: readonly Guest[], group: Guest, members: readonly Guest[], isAsked: (email: string) => boolean): Guest[] {
  const held = new Set(guests.map(lower))
  const wanted = new Set(members.map(lower))
  const joined = (guest: Guest): Guest => (guest.isGroup || !wanted.has(lower(guest)) ? guest : { ...guest, memberOf: [...(guest.memberOf ?? []), group.email], ...(guest.memberOf ? {} : { alone: true }) })
  const fresh = members.filter((member) => !held.has(lower(member)) && !isAsked(member.email))
  return [...guests.map(joined), group, ...fresh.map((member) => ({ ...member, memberOf: [group.email] }))]
}

export function withoutGroups(guests: readonly Guest[], gone: readonly Guest[]): Guest[] {
  const addresses = new Set(gone.map(({ email }) => email))
  return guests.flatMap((guest) => {
    if (addresses.has(guest.email)) return []
    const { memberOf, alone, ...itself } = guest
    const left = memberOf?.filter((group) => !addresses.has(group)) ?? []
    if (left.length === memberOf?.length || !memberOf) return [guest]
    if (left.length > 0) return [{ ...guest, memberOf: left }]
    return alone ? [itself] : []
  })
}

export function without(guests: readonly Guest[], email: string): Guest[] {
  const left = withoutGroups(guests, guests.filter((guest) => guest.email === email))
  return left.filter((guest) => !guest.isGroup || left.some((other) => other.memberOf?.includes(guest.email)))
}

export function merged(list: readonly Guest[], added: readonly Guest[]): Guest[] {
  const listed = new Set(list.map(lower))
  const grouped = new Map(added.filter(({ memberOf }) => memberOf).map((guest) => [lower(guest), guest]))
  return [...list.map((guest) => grouped.get(lower(guest)) ?? guest), ...added.filter((guest) => !listed.has(lower(guest)))]
}

export const people = <T extends { isGroup?: boolean }>(guests: readonly T[]): T[] => guests.filter((guest) => !guest.isGroup)
