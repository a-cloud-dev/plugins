import { useEffect, useShared } from '@a-cloud/ui'

const PLACES = { editor: 'unsaved.editor', create: 'unsaved.create' } as const

export function useUnsaved(place: keyof typeof PLACES, isUnsaved: boolean) {
  const [, tell] = useShared(PLACES[place], false)
  useEffect(() => {
    tell(isUnsaved)
    return () => tell(false)
  }, [isUnsaved])
}

export function useIsUnsaved(): boolean {
  const [isEditing] = useShared(PLACES.editor, false)
  const [isCreating] = useShared(PLACES.create, false)
  return isEditing || isCreating
}

export function useDraft<T extends object>(place: string, start: T) {
  const [held, hold] = useShared<{ changes: Partial<T> } | null>(`draft.${place}`, null)
  const set = (changes: Partial<T>) => hold((before) => ({ changes: { ...before?.changes, ...changes } }))
  const draft: T = { ...start, ...held?.changes }
  return { draft, set, forget: () => hold(null) }
}

export const isChanged = (now: object, before: object): boolean => JSON.stringify(now) !== JSON.stringify(before)
