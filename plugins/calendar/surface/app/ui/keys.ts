import type { KeyboardEvent } from 'react'

export function onEnter(run: () => void) {
  return (event: KeyboardEvent<HTMLElement>): void => {
    if (event.key === 's' && (event.metaKey || event.ctrlKey)) {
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
