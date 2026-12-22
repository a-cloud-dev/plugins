import { createContext, useContext } from 'react'

export type Roving = { active: string | null; first: string | null }

export const RovingContext = createContext<Roving>({ active: null, first: null })

export function useRovingProps(id: string): { tabIndex: 0 | -1; 'data-roving': string } {
  const { active, first } = useContext(RovingContext)
  const current = active ?? first
  return { tabIndex: current === id ? 0 : -1, 'data-roving': id }
}
