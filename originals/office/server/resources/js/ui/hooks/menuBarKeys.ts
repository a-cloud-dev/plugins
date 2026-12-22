import { useEffect, useRef } from 'react'

const MENU_BAR = '[role="menubar"] [role="menuitem"][tabindex="0"]'
const EDITING_SURFACE = 'main [contenteditable="true"], main textarea, main [role="grid"]'

export function focusMenuBar(root: ParentNode = document): boolean {
  const first = root.querySelector<HTMLElement>(MENU_BAR)
  first?.focus()
  return first !== null
}

export function focusEditingSurface(root: ParentNode = document): void {
  root.querySelector<HTMLElement>(EDITING_SURFACE)?.focus()
}

export function isMenuBarTrigger(event: { key: string; ctrlKey: boolean; metaKey: boolean; altKey: boolean; shiftKey: boolean }): boolean {
  return event.key === 'F10' && !event.ctrlKey && !event.metaKey && !event.altKey && !event.shiftKey
}

export function useMenuBarKeys(): void {
  const lone = useRef(false)
  useEffect(() => {
    const down = (event: KeyboardEvent) => {
      lone.current = event.key === 'Alt' && !event.repeat
      if (!isMenuBarTrigger(event)) return
      if (focusMenuBar()) event.preventDefault()
    }
    const up = (event: KeyboardEvent) => {
      const alone = lone.current && event.key === 'Alt'
      lone.current = false
      if (alone && !event.ctrlKey && !event.metaKey && !event.shiftKey && focusMenuBar()) event.preventDefault()
    }
    document.addEventListener('keydown', down)
    document.addEventListener('keyup', up)
    return () => {
      document.removeEventListener('keydown', down)
      document.removeEventListener('keyup', up)
    }
  }, [])
}
