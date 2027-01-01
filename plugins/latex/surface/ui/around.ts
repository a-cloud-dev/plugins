import { createContext, use } from 'react'
import type { Workspace } from '../core/workspace.ts'
import type { Runner } from '../tex/running.ts'

export type Side = 'files' | 'find' | 'remarks' | 'past' | 'symbols' | null
export type Pane = 'files' | 'text' | 'page' | 'remarks'
export type Around = { work: Workspace; runner: Runner; tell: (words: string, undo?: () => void) => void }

export const AroundContext = createContext<Around | null>(null)

export function useAround(): Around {
  const around = use(AroundContext)
  if (!around) throw new Error('nothing around')
  return around
}
