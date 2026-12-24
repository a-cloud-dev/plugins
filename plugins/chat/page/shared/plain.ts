import { withEmoji } from './emoji.ts'
import { listingOf } from './languages.ts'

const MARKED = /(^|[^\p{L}\p{N}])([*_~`])(?=\S)([^\n]*?\S)\2(?![\p{L}\p{N}])/gu

function bare(code: string): string {
  const listing = listingOf(code.replace(/^\n/, ''))
  if (listing.language !== '') return listing.code
  const inOneLine = listingOf(code.trimStart().replace(/^(\S+)\s+/, '$1\n'))
  return inOneLine.language !== '' && listingOf(inOneLine.code).family !== null ? inOneLine.code : code
}

export const plainOf = (text: string): string => withEmoji(text).replace(/```([\s\S]*?)(?:```|$)/g, (_, code: string) => ` ${bare(code)} `).replace(/```/g, ' ').replace(MARKED, '$1$3').replace(MARKED, '$1$3').replace(/\s+/g, ' ').trim()
