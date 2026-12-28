import { avatarLook } from '@a-cloud/ui/surface'
import { cut } from './marks.ts'

const PLAIN = new Set(['Enter', ' ', 'Tab', 'Shift', 'Control', 'Alt', 'Meta'])

export const made = <K extends keyof HTMLElementTagNameMap>(name: K, look: string, text = ''): HTMLElementTagNameMap[K] => {
  const element = document.createElement(name)
  if (look) element.className = look
  if (text) element.textContent = text
  return element
}

export function tagged(label: { name: string; colour: string }): HTMLElement {
  const tag = made('span', 'ac-chip ac-tinted label', label.name)
  tag.style.setProperty('--tone', `var(--signal-${label.colour}, var(--muted-foreground))`)
  return tag
}

export const marking = (text: string, words: string[]): (string | HTMLElement)[] => cut(text, words).map((part, at) => (at % 2 === 1 ? made('mark', '', part) : part))

export function markWithin(root: HTMLElement, words: string[]): void {
  if (words.length === 0) return
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT)
  const texts: Text[] = []
  while (walker.nextNode()) texts.push(walker.currentNode as Text)
  for (const text of texts) {
    const parts = marking(text.data, words)
    if (parts.length > 1) text.replaceWith(...parts)
  }
}

export function face(name: string): HTMLElement {
  const { initials, background, color, radius } = avatarLook(name)
  const held = made('span', 'face', initials)
  held.setAttribute('aria-hidden', 'true')
  Object.assign(held.style, { background, color, borderRadius: radius })
  return held
}

export const isKey = (event: KeyboardEvent): boolean => !event.ctrlKey && !event.metaKey && !event.altKey && !PLAIN.has(event.key)
