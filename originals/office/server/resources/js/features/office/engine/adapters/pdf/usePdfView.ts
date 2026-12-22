import { useSyncExternalStore } from 'react'
import { useSessionWindow } from '@/ui/hooks/useSessionWindow'
import type { EngineSession } from '@/ui/editor/engine/session'
import { EMPTY_PDF, type PdfView } from './types'

export function isPdfView(value: unknown): value is PdfView {
  return typeof value === 'object' && value !== null && 'pages' in value && 'fields' in value && 'annotations' in value
}

export function usePdfView(session: EngineSession): PdfView {
  return useSessionWindow(session, {}, isPdfView, EMPTY_PDF, true)
}

type Store = { page: number; request: { page: number; token: number }; listeners: Set<() => void> }

const stores = new WeakMap<EngineSession, Store>()

function storeOf(session: EngineSession): Store {
  const known = stores.get(session)
  if (known) return known
  const made: Store = { page: 1, request: { page: 0, token: 0 }, listeners: new Set() }
  stores.set(session, made)
  return made
}

function notify(store: Store): void {
  for (const listener of store.listeners) listener()
}

function subscribeTo(session: EngineSession) {
  const store = storeOf(session)
  return (listener: () => void) => {
    store.listeners.add(listener)
    return () => store.listeners.delete(listener)
  }
}

export function setCurrentPage(session: EngineSession, page: number): void {
  const store = storeOf(session)
  if (store.page === page) return
  store.page = page
  notify(store)
}

export function useCurrentPage(session: EngineSession): number {
  const store = storeOf(session)
  return useSyncExternalStore(subscribeTo(session), () => store.page, () => store.page)
}

export function goToPage(session: EngineSession, page: number): void {
  const store = storeOf(session)
  store.request = { page, token: store.request.token + 1 }
  notify(store)
}

export function useRequestedPage(session: EngineSession): { page: number; token: number } {
  const store = storeOf(session)
  return useSyncExternalStore(subscribeTo(session), () => store.request, () => store.request)
}
