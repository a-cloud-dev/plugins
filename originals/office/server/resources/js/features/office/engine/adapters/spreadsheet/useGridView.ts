import { useSessionWindow } from '@/ui/hooks/useSessionWindow'
import type { EngineSession } from '@/ui/editor/engine/session'
import { isGridView, type GridView } from './types'

export function useGridView<E>(session: EngineSession, query: object, empty: E, keepStale = false): GridView | E {
  return useSessionWindow(session, query, isGridView, empty, keepStale)
}
