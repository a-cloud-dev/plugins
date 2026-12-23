export type Piece = { text: string; isLink: boolean }

const ADDRESS = /(https?:\/\/[^\s<>"']*[^\s<>"'.,;:!?)\]])/g

export function piecesOf(text: string): Piece[] {
  return text
    .split(ADDRESS)
    .map((part, index) => ({ text: part, isLink: index % 2 === 1 }))
    .filter((piece) => piece.text !== '')
}

export function canOpen(address: string): boolean {
  return /^(?:https:\/\/|mailto:|tel:)/i.test(address)
}

export function allReachable(people: readonly string[]): boolean {
  return people.length > 0 && people.every((person) => /^[^\s:/@]+@[^\s:/@]+$/.test(person))
}

export function mailTo(people: readonly string[], subject: string): string {
  const to = people.map((person) => encodeURIComponent(person).replaceAll('%40', '@')).join(',')
  return `mailto:${to}${subject === '' ? '' : `?subject=${encodeURIComponent(subject)}`}`
}
