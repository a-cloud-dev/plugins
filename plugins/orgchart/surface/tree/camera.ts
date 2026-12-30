import { CARD, type Drawing, type Placed } from './layout.ts'

export type Mode = 'middle' | 'near' | 'top'
export type Camera = {
  x: number
  y: number
  scale: number
  width: number
  height: number
  pan: (x: number, y: number) => void
  zoom: (by: number, x?: number, y?: number) => void
  fit: (isSudden?: boolean) => void
  show: (one: Placed, mode?: Mode, isSudden?: boolean) => void
  measure: () => void
  toWorld: (x: number, y: number) => { x: number; y: number }
}

export const READABLE = 0.6
const LEAST = 0.08
const MOST = 1.6
const EDGE = 48
const MILLISECONDS = 220

export function cameraOf(view: HTMLElement, drawing: () => Drawing, changed: () => void): Camera {
  const isStill = matchMedia('(prefers-reduced-motion: reduce)').matches
  let gliding = 0

  const within = (value: number, content: number, room: number) => {
    const [least, most] = [Math.min(EDGE, room - content - EDGE), Math.max(EDGE, room - content - EDGE)]
    const spare = room * 0.6
    return Math.min(most + spare, Math.max(least - spare, value))
  }
  const set = (x: number, y: number, scale: number) => {
    const { width, height } = drawing()
    camera.scale = scale
    camera.x = within(x, width * scale, camera.width)
    camera.y = within(y, height * scale, camera.height)
    changed()
  }
  const glide = (x: number, y: number, scale: number, isSudden: boolean) => {
    cancelAnimationFrame(gliding)
    const from = { x: camera.x, y: camera.y, scale: camera.scale }
    const start = performance.now()
    const step = (now: number) => {
      const part = isSudden || isStill ? 1 : Math.min(1, (now - start) / MILLISECONDS)
      const eased = 1 - (1 - part) ** 3
      const between = (one: number, other: number) => one + (other - one) * eased
      set(between(from.x, x), between(from.y, y), between(from.scale, scale))
      if (part < 1) gliding = requestAnimationFrame(step)
    }
    step(start)
  }

  const camera: Camera = {
    x: 0,
    y: 0,
    scale: 1,
    width: 0,
    height: 0,
    pan: (x, y) => {
      cancelAnimationFrame(gliding)
      set(camera.x + x, camera.y + y, camera.scale)
    },
    zoom: (by, x = camera.width / 2, y = camera.height / 2) => {
      cancelAnimationFrame(gliding)
      const scale = Math.min(MOST, Math.max(LEAST, camera.scale * by))
      const grown = scale / camera.scale
      set(x - (x - camera.x) * grown, y - (y - camera.y) * grown, scale)
    },
    fit: (isSudden = false) => {
      const { width, height } = drawing()
      const scale = Math.max(LEAST, Math.min(1, (camera.width - 2 * EDGE) / width, (camera.height - 2 * EDGE) / height))
      glide((camera.width - width * scale) / 2, EDGE, scale, isSudden)
    },
    show: (one, mode = 'near', isSudden = false) => {
      const scale = Math.max(camera.scale, READABLE)
      const [x, y] = [one.x * scale, one.y * scale]
      const [width, height] = [CARD.width * scale, CARD.height * scale]
      const isInside = (at: number, size: number, room: number) => at >= EDGE / 2 && at + size <= room - EDGE / 2
      const isSeen = scale === camera.scale && isInside(camera.x + x, width, camera.width) && isInside(camera.y + y, height, camera.height)
      if (isSeen && mode === 'near') return
      glide((camera.width - width) / 2 - x, (mode === 'top' ? EDGE : camera.height * 0.38) - y, scale, isSudden)
    },
    measure: () => {
      camera.width = view.clientWidth
      camera.height = view.clientHeight
    },
    toWorld: (x, y) => ({ x: (x - camera.x) / camera.scale, y: (y - camera.y) / camera.scale }),
  }
  return camera
}
