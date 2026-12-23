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

export const isKey = (event: KeyboardEvent): boolean => !event.ctrlKey && !event.metaKey && !event.altKey && !PLAIN.has(event.key)
