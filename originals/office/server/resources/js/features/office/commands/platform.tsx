import { createContext, useContext } from 'react'

export const PlatformContext = createContext(false)

export function useIsApple(): boolean {
  return useContext(PlatformContext)
}
