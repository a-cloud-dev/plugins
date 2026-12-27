import { useEffect } from 'react'

export function useReturn() {
  useEffect(() => {
    let last: HTMLElement | null = null
    const isNowhere = () => document.activeElement === null || document.activeElement === document.body
    const entered = ({ target }: FocusEvent) => {
      if (target instanceof HTMLElement) last = target
    }
    const left = () => setTimeout(() => {
      if (document.hasFocus() && isNowhere()) last = null
    })
    const back = ({ target }: FocusEvent) => {
      if (target === window && isNowhere() && last?.isConnected && matchMedia('(pointer: fine)').matches) last.focus({ preventScroll: true })
    }
    addEventListener('focusin', entered)
    addEventListener('focusout', left)
    addEventListener('focus', back)
    return () => {
      removeEventListener('focusin', entered)
      removeEventListener('focusout', left)
      removeEventListener('focus', back)
    }
  }, [])
}
