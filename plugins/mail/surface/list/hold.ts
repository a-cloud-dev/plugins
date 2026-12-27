import type { ListData, Tell } from './types.ts'

const LONG_MS = 500
const STILL = 10

const rowOf = (event: Event, within: string): string | undefined => (event.target instanceof Element ? event.target.closest(within)?.closest<HTMLElement>('.row')?.dataset.id : undefined)

export function hearHold(list: HTMLElement, read: () => ListData, tell: Tell): void {
  let timer = 0
  let from = { x: 0, y: 0 }
  let held = false
  const drop = () => clearTimeout(timer)
  list.addEventListener('pointerdown', (event) => {
    held = false
    drop()
    const id = rowOf(event, '.row')
    if (event.pointerType !== 'touch' || id === undefined || !read().selectable) return
    from = { x: event.clientX, y: event.clientY }
    timer = window.setTimeout(() => {
      held = true
      tell('choose', { id })
    }, LONG_MS)
  })
  list.addEventListener('pointermove', (event) => {
    if (Math.hypot(event.clientX - from.x, event.clientY - from.y) > STILL) drop()
  })
  for (const name of ['pointerup', 'pointercancel', 'scroll']) list.addEventListener(name, drop, { passive: true })
  list.addEventListener(
    'click',
    (event) => {
      const id = rowOf(event, '.main')
      const isTap = id !== undefined && event instanceof PointerEvent && event.pointerType === 'touch' && read().chosen.length > 0
      if (!held && !isTap) return
      if (!held && isTap) tell('choose', { id })
      held = false
      event.stopPropagation()
      event.preventDefault()
    },
    true,
  )
}
