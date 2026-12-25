import { useEffect } from 'react'
import { tell } from './link'

export function useUnsaved(isUnsaved: boolean): void {
  useEffect(() => {
    if (!isUnsaved) return undefined
    tell('unsaved', { isUnsaved: true })
    return () => tell('unsaved', { isUnsaved: false })
  }, [isUnsaved])
}
