import { useT } from '@a-cloud/ui'

export const PARTS = ['sender', 'kind', 'year', 'month', 'day', 'number', 'name'] as const

export const USUAL = '{sender}/{year}/{day} {kind} {number}'

const FOLDERS = 6
const PIECE = /\{([^{}]*)\}/g

export function usePattern() {
  const t = useT()
  const wordOf = (part: (typeof PARTS)[number]) => t(`part.${part}`)
  const partOf = (word: string) => PARTS.find((part) => wordOf(part).toLowerCase() === word.trim().toLowerCase())
  const isKnown = (word: string) => partOf(word) !== undefined
  return {
    wordOf,
    shown: (stored: string): string => stored.replace(PIECE, (all, word: string) => {
      const part = PARTS.find((one) => one === word)
      return part ? `{${wordOf(part)}}` : all
    }),
    stored: (shown: string): string => shown.replace(PIECE, (all, word: string) => `{${partOf(word) ?? word}}`),
    wrongIn: (shown: string): string => {
      const words = [...shown.matchAll(PIECE)].map(([, word]) => word ?? '')
      const unknown = words.find((word) => !isKnown(word))
      if (unknown !== undefined) return t('filing.unknown')
      if (/[{}]/.test(shown.replace(PIECE, ''))) return t('filing.bracket')
      const levels = shown.split('/')
      if (levels.length > FOLDERS + 1 || levels.some((level) => level.trim() === '')) return t('filing.levels')
      return levels.at(-1)?.includes('{') ? '' : t('filing.same')
    },
  }
}
