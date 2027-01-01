import type { Sort } from '../generated.ts'

export type By = 'person' | 'program' | 'assistant' | 'rule' | 'undo' | 'paper'

export type Step = {
  what: 'sender' | 'kind' | 'date' | 'amount' | 'number' | 'archive' | 'tags' | 'own' | 'due' | 'done' | 'sure' | 'away'
  name: string | null
  sort: Sort | null
  was: string[]
  now: string[]
}

export type Remark = { id: number; made: string; text: string }

export type Known = { added: string; notes: Remark[]; moments: { made: string; by: By; steps: Step[] }[] }

export type Weight = { count: number; bytes: number; most: number; fits: boolean; wordy: boolean; parts: number[][] }
