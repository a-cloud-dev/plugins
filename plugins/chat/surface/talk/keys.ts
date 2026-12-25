import { useEffect } from 'react'
import { useLink } from './context.ts'
import { writeIn } from './ready.ts'

type Pressed = Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'metaKey' | 'altKey' | 'shiftKey'>

const KEYS: Record<string, string> = {
  'mod+g': 'jump',
  'mod+f': 'searchHere',
  'mod+.': 'shortcuts',
  'mod+alt+e': 'search',
  'mod+alt+u': 'unreadOnly',
  'mod+alt+z': 'clearFilter',
  'mod+alt+r': 'react',
  'mod+shift+1': 'activity',
  'mod+shift+2': 'chat',
  'mod+shift+3': 'teams',
  'mod+shift+4': 'meetings',
  'mod+shift+5': 'calls',
  'mod+shift+d': 'decline',
  'alt+n': 'message',
  'alt+j': 'newest',
  'alt+r': 'answer',
  'alt+shift+a': 'acceptVideo',
  'alt+shift+s': 'acceptAudio',
  'alt+shift+l': 'focusList',
  'alt+shift+m': 'focusMessages',
  'alt+shift+r': 'focusWriting',
  'alt+shift+o': 'attach',
  'alt+arrowdown': 'next',
  'alt+arrowup': 'previous',
  'alt+shift+arrowdown': 'nextUnread',
  'alt+shift+arrowup': 'previousUnread',
  'shift+escape': 'readAll',
}

export function keyOf(event: Pressed): string | null {
  const [, plain] = /^(?:Key|Digit)(.)$/.exec(event.code) ?? []
  const key = (event.altKey || event.shiftKey ? (plain ?? event.key) : event.key).toLowerCase()
  const held = [event.ctrlKey || event.metaKey ? 'mod' : '', event.altKey ? 'alt' : '', event.shiftKey ? 'shift' : ''].filter(Boolean)
  return held.length === 0 ? null : (KEYS[[...held, key].join('+')] ?? null)
}

const isWritingIn = (target: EventTarget | null): boolean => target instanceof HTMLElement && (target.isContentEditable || target.matches('input, textarea'))

const last = <T,>(all: ArrayLike<T>): T | undefined => all[all.length - 1]
const focus = (place: string) => last(document.querySelectorAll<HTMLElement>(place))?.focus()
const press = (place: string) => last(document.querySelectorAll<HTMLElement>(place))?.click()

const HERE: Record<string, () => void> = {
  focusList: () => (document.querySelector<HTMLElement>('.conv[aria-current]') ?? document.querySelector<HTMLElement>('.conv'))?.focus(),
  focusMessages: () => focus('.main .message[data-id]'),
  focusWriting: () => writeIn(last(document.querySelectorAll<HTMLElement>('.composer .rich, .composer .start'))),
  unreadOnly: () => dispatchEvent(new Event('only-unread')),
  clearFilter: () => press('.chip[aria-pressed=true]'),
  attach: () => press('.composer .attach input'),
  newest: () => press('.main .newest'),
  react: () => {
    focus('.main .message[data-id]')
    document.activeElement?.dispatchEvent(new KeyboardEvent('keydown', { key: 'r', bubbles: true, cancelable: true }))
  },
}

export function useKeys(own: Record<'readAll' | 'answer', () => void>) {
  const { data, tell } = useLink()
  const isOpen = data.thread !== null
  useEffect(() => {
    const pressed = (event: KeyboardEvent) => {
      if (event.defaultPrevented) return
      const does = keyOf(event)
      if (does === null && event.key === 'Escape') {
        event.preventDefault()
        if (isOpen) tell('thread', null)
        else own.readAll()
        return
      }
      if (does === null) {
        const isLetter = event.key.length === 1 && event.key !== ' ' && !event.ctrlKey && !event.metaKey && !event.altKey
        if (!isWritingIn(event.target) && isLetter) writeIn(last(document.querySelectorAll<HTMLElement>('.composer .rich')))
        return
      }
      event.preventDefault()
      const here = does === 'answer' ? own.answer : HERE[does]
      if (here) here()
      else tell('key', does)
    }
    addEventListener('keydown', pressed)
    return () => removeEventListener('keydown', pressed)
  })
}
