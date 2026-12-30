import { useSyncExternalStore } from 'react'

export const NARROW = '(max-width: 759px)'

export const isNarrow = (): boolean => matchMedia(NARROW).matches

function listen(changed: () => void): () => void {
  const small = matchMedia(NARROW)
  small.addEventListener('change', changed)
  return () => small.removeEventListener('change', changed)
}

export const useNarrow = (): boolean => useSyncExternalStore(listen, isNarrow)
