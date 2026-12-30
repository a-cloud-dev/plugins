import type { Guest } from './editorDraft'

export function withGroup(guests: readonly Guest[], group: Guest, members: readonly Guest[], isAsked: (email: string) => boolean): Guest[] {
  const held = new Set(guests.map(({ email }) => email.toLowerCase()))
  const fresh = members.filter(({ email }) => !held.has(email.toLowerCase()) && !isAsked(email))
  return [...guests, group, ...fresh.map((member) => ({ ...member, memberOf: group.email }))]
}

export function withoutGroups(guests: readonly Guest[], gone: readonly Guest[]): Guest[] {
  const addresses = new Set(gone.map(({ email }) => email))
  return guests.filter(({ email, memberOf }) => !addresses.has(email) && !(memberOf && addresses.has(memberOf)))
}

export function without(guests: readonly Guest[], email: string): Guest[] {
  const left = withoutGroups(guests, guests.filter((guest) => guest.email === email))
  return left.filter((guest) => !guest.isGroup || left.some((other) => other.memberOf === guest.email))
}

export const people = <T extends { isGroup?: boolean }>(guests: readonly T[]): T[] => guests.filter((guest) => !guest.isGroup)
