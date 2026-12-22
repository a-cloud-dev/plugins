import { useSessionWindow } from '@/ui/hooks/useSessionWindow'
import type { EngineSession } from '@/ui/editor/engine/session'
import { EMPTY_DECK } from './empty'
import type { DeckView } from './types'

const QUERY = {}

function isDeckView(value: unknown): value is DeckView {
  return typeof value === 'object' && value !== null && 'slides' in value && 'shapes' in value && 'slideSize' in value
}

export function useDeckView(session: EngineSession): DeckView {
  return useSessionWindow(session, QUERY, isDeckView, EMPTY_DECK)
}
