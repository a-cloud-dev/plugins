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
    const doc = kind === 'folder' || kind === 'file' ? undefined : read(entry)
    if (doc) return [{ path, text: doc }]
    return blob && kind !== 'text' ? [{ path, blob }] : []
  })
}
