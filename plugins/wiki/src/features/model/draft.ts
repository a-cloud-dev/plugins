import { useReducer } from 'react'

export function useDraft<T extends object>(initial: T): [T, (patch: Partial<T>) => void] {
  const [patch, apply] = useReducer((state: Partial<T>, next: Partial<T>) => ({ ...state, ...next }), {})
  return [{ ...initial, ...patch }, apply]
}
