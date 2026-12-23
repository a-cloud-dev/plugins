const PLAIN = new Set(['Enter', ' ', 'Tab', 'Shift', 'Control', 'Alt', 'Meta'])

export const made = <K extends keyof HTMLElementTagNameMap>(name: K, look: string, text = ''): HTMLElementTagNameMap[K] => {
  const element = document.createElement(name)
  if (look) element.className = look
  if (text) element.textContent = text
  return element
}

export function tagged(label: { name: string; colour: string }): HTMLElement {
  const tag = made('span', 'label', label.name)
  tag.style.setProperty('--tone', `var(--signal-${label.colour}, var(--muted-foreground))`)
  return tag
}

export function marking(text: string, words: string[]): (string | HTMLElement)[] {
  if (words.length === 0) return [text]
  const wanted = [...words].sort((a, b) => b.length - a.length).map((word) => word.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'))
  return text.split(new RegExp(`(${wanted.join('|')})`, 'giu')).map((part, at) => (at % 2 === 1 ? made('mark', '', part) : part))
}

export const isKey = (event: KeyboardEvent): boolean => !event.ctrlKey && !event.metaKey && !event.altKey && !PLAIN.has(event.key)
