import { existsSync, readFileSync } from 'node:fs'
import type { EngineSession } from '@/ui/editor/engine/session'
import { kindBuilt, openKind } from '../realKind'

const CORPUS = '../crates/office/tests/corpus/pptx'

export const deckWasmBuilt = kindBuilt('presentation') && existsSync(`${CORPUS}/font-color.pptx`)

export function corpusDeck(name = 'font-color.pptx'): Uint8Array {
  return readFileSync(`${CORPUS}/${name}`)
}

export function openDeck(name = 'font-color.pptx'): Promise<EngineSession> {
  return openKind('presentation', name, corpusDeck(name))
}
