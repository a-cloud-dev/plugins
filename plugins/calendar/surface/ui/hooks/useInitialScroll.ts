import { useEffect, useEffectEvent, type RefObject } from 'react'

export function useInitialScroll(ref: RefObject<HTMLElement | null>, top: number, resetKey: string): void {
  const initial = useEffectEvent(() => top)
  useEffect(() => {
    const element = ref.current
    if (element) element.scrollTop = initial()
  }, [ref, resetKey])
}
