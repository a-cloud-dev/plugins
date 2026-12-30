import { useFormat } from '@a-cloud/ui'
import type { Kind } from './types.ts'

export type Said = { item: string; kind: Kind; title: string; words: string; files: [string, string][] }

export function useWords() {
  const { when } = useFormat()
  return (kind: Kind, words: string) => (kind === 'date' && words !== '' ? when(words, 'date') : words)
}
