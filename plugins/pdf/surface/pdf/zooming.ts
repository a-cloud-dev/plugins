import { useEffect, type RefObject } from 'react'
import type { Host } from './host.ts'
import { stepped } from './layout.ts'

const bounded = (zoom: number): number => Math.min(6.4, Math.max(0.1, zoom))

export function useWheelZoom(box: RefObject<HTMLDivElement | null>, host: Host): void {
  useEffect(() => {
    const element = box.current
    if (!element) return
    const turn = (event: WheelEvent) => {
      if (!event.ctrlKey && !event.metaKey) return
      event.preventDefault()
      const { zoom } = host.frame.get()
      const next = Math.abs(event.deltaY) < 40 ? zoom * Math.exp(-event.deltaY / 200) : stepped(zoom, event.deltaY < 0 ? 1 : -1)
      host.frame.set({ fit: null, zoom: bounded(next) })
    }
    element.addEventListener('wheel', turn, { passive: false })
    return () => element.removeEventListener('wheel', turn)
  }, [box, host])
}

function apart(touches: TouchList): number {
  const [one, two] = [touches[0], touches[1]]
  return one && two ? Math.hypot(one.clientX - two.clientX, one.clientY - two.clientY) : 0
}

export function usePinch(box: RefObject<HTMLDivElement | null>, host: Host): void {
  useEffect(() => {
    const element = box.current
    if (!element) return
    let from: { far: number; zoom: number } | null = null
    const start = ({ touches }: TouchEvent) => {
      from = touches.length === 2 ? { far: apart(touches), zoom: host.frame.get().zoom } : null
    }
    const move = (event: TouchEvent) => {
      if (!from || event.touches.length !== 2 || from.far === 0) return
      event.preventDefault()
      host.frame.set({ fit: null, zoom: bounded((from.zoom * apart(event.touches)) / from.far) })
    }
    element.addEventListener('touchstart', start, { passive: true })
    element.addEventListener('touchmove', move, { passive: false })
    element.addEventListener('touchend', start, { passive: true })
    return () => {
      element.removeEventListener('touchstart', start)
      element.removeEventListener('touchmove', move)
      element.removeEventListener('touchend', start)
    }
  }, [box, host])
}
