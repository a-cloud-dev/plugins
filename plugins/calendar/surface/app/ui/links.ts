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
