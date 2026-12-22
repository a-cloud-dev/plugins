import { useEffect, type RefObject } from 'react'

export function useFullscreen(ref: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    const element = ref.current
    void element?.requestFullscreen?.().catch(() => undefined)
    return () => {
      if (document.fullscreenElement) void document.exitFullscreen().catch(() => undefined)
    }
  }, [ref])
}
