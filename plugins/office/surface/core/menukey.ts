const isMenuKey = ({ key, shiftKey, ctrlKey, metaKey, altKey }: KeyboardEvent): boolean => key === 'F10' && shiftKey && !ctrlKey && !metaKey && !altKey

export function menuByKey(event: KeyboardEvent): void {
  if (!isMenuKey(event)) return
  const { activeElement } = document
  const at = activeElement?.querySelector('[aria-current="true"]') ?? activeElement
  if (!at) return
  const { left, top, height } = at.getBoundingClientRect()
  const asked = new MouseEvent('contextmenu', { bubbles: true, cancelable: true, button: 2, clientX: left + 1, clientY: top + height / 2 })
  if (!at.dispatchEvent(asked)) event.preventDefault()
}
