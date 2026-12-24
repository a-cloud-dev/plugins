import { useSyncExternalStore } from 'react'

export function useMediaQuery(query: string): boolean {
  return useSyncExternalStore(
    (notify) => {
      const list = matchMedia(query)
      list.addEventListener('change', notify)
      return () => list.removeEventListener('change', notify)
    },
    () => matchMedia(query).matches,
    () => false,
  )
}

export const PHONE_QUERY = '(max-width: 719px)'
export const SMALL_QUERY = '(max-width: 767px)'
export const TABLET_QUERY = '(max-width: 1023px)'

export function useIsPhone(): boolean {
  return useMediaQuery(PHONE_QUERY)
}

export function useIsSmall(): boolean {
  return useMediaQuery(SMALL_QUERY)
}

export function useIsTablet(): boolean {
  return useMediaQuery(TABLET_QUERY)
}

export function useIsCoarsePointer(): boolean {
  return useMediaQuery('(pointer: coarse)')
}

export function usePrefersReducedMotion(): boolean {
  return useMediaQuery('(prefers-reduced-motion: reduce)')
}
