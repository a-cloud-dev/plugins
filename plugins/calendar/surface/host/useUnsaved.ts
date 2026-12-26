import { useEffect } from 'react'
import { hold } from './link'

export function useUnsaved(isUnsaved: boolean): void {
  useEffect(() => (isUnsaved ? hold() : undefined), [isUnsaved])
}
