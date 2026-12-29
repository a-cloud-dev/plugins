import { createContext, use } from 'react'
import type { Workspace } from '../core/workspace.ts'
import type { Runner } from '../tex/running.ts'

export type Side = 'files' | 'find' | null
export type Pane = 'files' | 'text' | 'page'
export type Around = { work: Workspace; runner: Runner; tell: (words: string) => void }

export const AroundContext = createContext<Around | null>(null)

export function useAround(): Around {
  const around = use(AroundContext)
  if (!around) throw new Error('nothing around')
  return around
}
