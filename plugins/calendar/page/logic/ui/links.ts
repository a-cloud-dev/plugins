import type { Link } from '../engine/model'

export type Piece = { text: string; isLink: boolean }

const ADDRESS = /(https?:\/\/[^\s<>"']*[^\s<>"'.,;:!?)\]])/g

export function piecesOf(text: string): Piece[] {
  return text
    .split(ADDRESS)
    .map((part, index) => ({ text: part, isLink: index % 2 === 1 }))
    .filter((piece) => piece.text !== '')
}

export function canOpen(address: string): boolean {
  return /^(?:https:\/\/|mailto:|tel:|\/apps\/[a-z])/i.test(address)
}

export function allReachable(people: readonly string[]): boolean {
  return people.length > 0 && people.every((person) => /^[^\s:/@]+@[^\s:/@]+$/.test(person))
}

export function fileId(address: string): string | null {
  return /^\/f\/(\d{1,15})$/.exec(address)?.[1] ?? null
}

export function filesOf(links: readonly Link[]): Link[] {
  return links.filter(({ href }) => fileKey(href) !== null || fileId(href) !== null).sort((one, other) => one.title.localeCompare(other.title))
}

export function fileKey(address: string): string | null {
  return /^urn:uuid:([0-9a-f-]{36})$/.exec(address)?.[1] ?? null
}
