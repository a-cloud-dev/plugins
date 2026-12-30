import type { Text } from '@codemirror/state'
import { factsOf, type Facts } from '../editor/scan.ts'
import type { Source } from '../tex/typesetter.ts'
import type { Entry } from './given.ts'

type Read = (entry: Entry) => Text | undefined

export function factsIn(entries: readonly Entry[], read: Read): Facts[] {
  return entries.flatMap((entry) => {
    const doc = entry.kind === 'folder' || entry.kind === 'file' ? undefined : read(entry)
    return doc ? [factsOf(entry.path, doc)] : []
  })
}

export function sourcesIn(entries: readonly Entry[], read: Read): Source[] {
  return entries.flatMap((entry): Source[] => {
    const { path, kind, blob } = entry
    if (kind === 'file' || kind === 'linked') return blob ? [{ path, blob }] : []
    const doc = kind === 'text' ? read(entry) : undefined
    return doc ? [{ path, text: doc }] : []
  })
}
