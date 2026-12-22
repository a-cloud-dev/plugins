import { useEffect, type RefObject } from 'react'

export function useSelectionMarker(ref: RefObject<HTMLTextAreaElement | null>, active: boolean, version: number): void {
  useEffect(() => {
    const element = ref.current
    if (!element || (element.value !== '' && element.value !== ' ')) return
    element.value = active ? ' ' : ''
    if (active && element === element.ownerDocument.activeElement) element.select()
  }, [ref, active, version])
}
