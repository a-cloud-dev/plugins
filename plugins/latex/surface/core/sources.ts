import type { Text } from '@codemirror/state'
import { factsOf, type Facts } from '../editor/scan.ts'
import type { Source } from '../tex/typesetter.ts'
import type { Entry } from './given.ts'

type Read = (id: string) => Text | undefined

export function factsIn(entries: readonly Entry[], read: Read): Facts[] {
  return entries.flatMap(({ id, path, kind }) => {
    const doc = kind === 'text' ? read(id) : undefined
    return doc ? [factsOf(path, doc)] : []
  })
}

export function sourcesIn(entries: readonly Entry[], read: Read): Source[] {
  return entries.flatMap(({ id, path, kind, blob }): Source[] => {
    if (kind === 'file') return blob ? [{ path, blob }] : []
    const doc = kind === 'text' ? read(id) : undefined
    return doc ? [{ path, text: doc }] : []
  })
}
