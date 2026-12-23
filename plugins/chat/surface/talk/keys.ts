import { useEffect } from 'react'
import { useLink } from './context.ts'

const WITH_MOD: Record<string, string> = { j: 'jump', '/': 'shortcuts', f: 'searchHere', '.': 'details' }
const WITH_SHIFT: Record<string, string> = { a: 'unreads', m: 'activity', s: 'later', l: 'channels', y: 'status', k: 'message', i: 'details' }

export function keyOf(event: Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'metaKey' | 'altKey' | 'shiftKey'>): string | null {
  const key = event.key.length === 1 ? event.key.toLowerCase() : event.key
  if (event.altKey && (key === 'ArrowDown' || key === 'ArrowUp')) {
    const way = key === 'ArrowDown' ? 'next' : 'previous'
    return event.shiftKey ? `${way}Unread` : way
  }
  if (event.ctrlKey || event.metaKey) return (event.shiftKey ? WITH_SHIFT : WITH_MOD)[key] ?? null
  return null
}

const isWritingIn = (target: EventTarget | null): boolean => target instanceof HTMLElement && target.matches('input, textarea')

export function useKeys(readAll: () => void) {
  const { data, tell } = useLink()
  const isOpen = data.thread !== null
  useEffect(() => {
    const pressed = (event: KeyboardEvent) => {
      if (event.defaultPrevented) return
      const isWriting = isWritingIn(event.target)
      if (event.key === 'Escape') {
        event.preventDefault()
        if (isOpen) tell('thread', null)
        else readAll()
        return
      }
      if (!isWriting && event.key.length === 1 && event.key !== ' ' && !event.ctrlKey && !event.metaKey && !event.altKey) {
        const composers = document.querySelectorAll<HTMLElement>('.composer textarea')
        composers[composers.length - 1]?.focus()
        return
      }
      const does = keyOf(event)
      if (does === null) return
      event.preventDefault()
      tell('key', does)
    }
    addEventListener('keydown', pressed)
    return () => removeEventListener('keydown', pressed)
  })
}
