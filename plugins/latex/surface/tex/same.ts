import type { Text } from '@codemirror/state'
import type { Source } from './typesetter.ts'

const isSameText = (one: Text, other: Text): boolean => one === other || one.eq(other)

function isSame(one: Source, other: Source | undefined): boolean {
  if (!other || one.path !== other.path) return false
  if ('text' in one) return 'text' in other && isSameText(one.text, other.text)
  return 'blob' in other && one.blob === other.blob
}

export const areSame = (one: readonly Source[], other: readonly Source[]): boolean => one.length === other.length && one.every((source, at) => isSame(source, other[at]))
