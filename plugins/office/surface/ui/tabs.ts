import { useEffect, useRef, useState } from 'react'
import type { Tab } from './ribbon.ts'

export const NARROW = 700
const WRITING = ['.pane', '.cell-card', '.formula-bar'].flatMap((place) => [`${place} textarea`, `${place} input:not([type=checkbox])`]).join()

export function useTabs(tabs: readonly Tab[]) {
  const [current, onChoose] = useState('home')
  const [open, onFold] = useState(innerHeight > 480 && innerWidth > NARROW)
  const before = useRef<string | null>(null)
  const known = tabs.some(({ key }) => key === current)
  useEffect(() => {
    const tab = tabs.find(({ key }) => key === current)
    if (tab && !tab.context) before.current = current
    if (!tab) onChoose(before.current ?? 'home')
  }, [current, known])
  useEffect(() => {
    const fold = (event: KeyboardEvent) => {
      if (event.key !== 'F1' || !event.ctrlKey) return
      event.preventDefault()
      onFold((held) => !held)
    }
    addEventListener('keydown', fold)
    return () => removeEventListener('keydown', fold)
  }, [])
  useEffect(() => {
    const fold = ({ target }: FocusEvent) => innerWidth <= NARROW && (target as Element).matches(WRITING) && onFold(false)
    addEventListener('focusin', fold)
    return () => removeEventListener('focusin', fold)
  }, [])
  return { current: known ? current : (before.current ?? 'home'), onChoose, open, onFold }
}
