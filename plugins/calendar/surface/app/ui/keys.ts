import type { KeyboardEvent } from 'react'

const isSave = (event: KeyboardEvent<HTMLElement>): boolean => event.key === 's' && (event.metaKey || event.ctrlKey)

const isChosen = (target: EventTarget): boolean => target instanceof HTMLElement && target.role === 'radio' && target.ariaChecked === 'true'

export function onSaveKeys(run: () => void) {
  return (event: KeyboardEvent<HTMLElement>): void => {
    const isEnter = event.key === 'Enter' && (event.metaKey || event.ctrlKey)
    if (!isSave(event) && !isEnter) return
    event.preventDefault()
    run()
  }
}

export function onEnter(run: () => void) {
  return (event: KeyboardEvent<HTMLElement>): void => {
    if (isSave(event) || (event.key === 'Enter' && isChosen(event.target))) {
      event.preventDefault()
      run()
      return
    }
    if (event.key !== 'Enter' || event.nativeEvent.isComposing || event.defaultPrevented) return
    const target = event.target
    const isLine = target instanceof HTMLInputElement
    if (!isLine && !(event.metaKey || event.ctrlKey)) return
    event.preventDefault()
    run()
  }
}
