const BOM = 0xfeff
const BEGIN = /^BEGIN:VCARD\s*$/im

export function splitCards(text: string, perPart: number): string[] {
  const normalized = text.charCodeAt(0) === BOM ? text.slice(1) : text
  const cards = normalized.split(/(?=^BEGIN:VCARD\s*$)/im).filter((part) => BEGIN.test(part))
  const parts: string[] = []
  for (let at = 0; at < cards.length; at += perPart) parts.push(cards.slice(at, at + perPart).join(''))
  return parts
}

export function countCards(text: string): number {
  return text.split(/^BEGIN:VCARD\s*$/gim).length - 1
}
