import { useEffect } from 'react'
import { isListed } from '../../page/shared/keys.ts'
import { useLink } from './context.ts'
import { reached } from './reached.ts'
import { writeIn } from './ready.ts'

type Pressed = Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'metaKey' | 'altKey' | 'shiftKey'>

export const KEYS: Record<string, string> = {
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
  'alt+shift+a': 'accept',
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
const focus = (place: string) => {
  reached.now()
  last(document.querySelectorAll<HTMLElement>(place))?.focus()
}
const press = (place: string) => last(document.querySelectorAll<HTMLElement>(place))?.click()

const HERE: Record<string, () => void> = {
  focusList: () => (document.querySelector<HTMLElement>('.conv[aria-current]') ?? document.querySelector<HTMLElement>('.conv'))?.focus(),
  focusMessages: () => focus('.main .message[data-id]'),
  focusWriting: () => {
    const field = last(document.querySelectorAll<HTMLElement>('.composer .rich, .composer .start'))
    if (field?.matches('.start')) field.click()
    else writeIn(field)
  },
  dial: () => focus('.dial .find input'),
  unreadOnly: () => dispatchEvent(new Event('only-unread')),
  clearFilter: () => press('.chip[aria-pressed=true]'),
  attach: () => press('.composer .attach input'),
  newest: () => press('.main .newest'),
  react: () => {
    focus('.main .message[data-id]')
    document.activeElement?.dispatchEvent(new KeyboardEvent('keydown', { key: 'r', bubbles: true, cancelable: true }))
  },
}

const TYPED = 'type:'

const writing = () => last(document.querySelectorAll<HTMLElement>('.composer .rich'))

function write(letter = '') {
  writeIn(writing())
  if (letter !== '') document.execCommand('insertText', false, letter)
}

export const RELAYED = 'relayed-key'

type Own = Record<'readAll' | 'answer', () => void>

export function useKeys(own: Own | null) {
  const { data, tell, part } = useLink()
  const isOpen = data.thread !== null
  useEffect(() => {
    const isHere = (does: string) => part === 'all' || isListed(does) === (part === 'list')
    const run = (does: string) => {
      if (does.startsWith(TYPED)) return write(does.slice(TYPED.length))
      if (does === 'answer') return own?.answer()
      if (does === 'escape') return isOpen ? tell('thread', null) : own?.readAll()
      HERE[does]?.()
    }
    const press = (does: string) => (isHere(does) ? run(does) : tell('do', does))
    const pressed = (event: KeyboardEvent) => {
      if (event.defaultPrevented) return
      const does = keyOf(event) ?? (event.key === 'Escape' ? 'escape' : null)
      if (does === null) {
        const isLetter = event.key.length === 1 && event.key !== ' ' && !event.ctrlKey && !event.metaKey && !event.altKey
        if (isWritingIn(event.target) || !isLetter) return
        if (isHere(TYPED)) return writeIn(writing())
        event.preventDefault()
        return tell('do', `${TYPED}${event.key}`)
      }
      event.preventDefault()
      if (does === 'answer' || does === 'escape' || does in HERE) press(does)
      else tell('key', does)
    }
    const relayed = (event: Event) => (event instanceof CustomEvent ? run(String(event.detail)) : undefined)
    addEventListener('keydown', pressed)
    addEventListener(RELAYED, relayed)
    return () => {
      removeEventListener('keydown', pressed)
      removeEventListener(RELAYED, relayed)
    }
  })
}
