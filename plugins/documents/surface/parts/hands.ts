import type { Grid } from './grid.ts'
import type { Leaves } from './leaves.ts'

export type Doing = 'left' | 'right' | 'back' | 'on' | 'cut' | 'remove'
type Given = { room: HTMLElement; leaves: Leaves; grid: Grid; act: (what: Doing) => void; draw: () => void; undo: () => void }

const ARROWS = { ArrowLeft: 'left', ArrowRight: 'right', ArrowUp: 'up', ArrowDown: 'down' } as const
const ACTS: Record<string, Doing> = { r: 'right', R: 'left', Delete: 'remove', Backspace: 'remove', s: 'cut' }

const isArrow = (key: string): key is keyof typeof ARROWS => key in ARROWS

const keyOf = (target: EventTarget | null): string => (target instanceof Element ? (target.closest<HTMLElement>('.tile')?.dataset['key'] ?? '') : '')

function range({ flat }: Leaves, from: string, to: string): string[] {
  const [one, other] = [from, to].map((key) => flat.findIndex((leaf) => leaf.key === key))
  return flat.slice(Math.min(one ?? 0, other ?? 0), Math.max(one ?? 0, other ?? 0) + 1).map(({ key }) => key)
}

export function choosing({ room, leaves, grid, draw }: Given): void {
  room.addEventListener('click', (event) => {
    const key = keyOf(event.target)
    if (!key) return
    if (event.shiftKey && grid.current) leaves.choose([...leaves.chosen, ...range(leaves, grid.current, key)])
    else leaves.toggle(key)
    grid.current = key
    draw()
  })
}

export function keys({ room, leaves, grid, act, draw, undo }: Given): void {
  const step = (event: KeyboardEvent, way: (typeof ARROWS)[keyof typeof ARROWS]) => {
    if (event.altKey) return act(way === 'left' || way === 'up' ? 'back' : 'on')
    const from = grid.current
    grid.current = grid.beside(way)
    if (event.shiftKey) leaves.choose([...leaves.chosen, from, grid.current])
    draw()
    grid.focus()
  }
  const press = (event: KeyboardEvent): boolean => {
    const { key, ctrlKey, metaKey } = event
    if (ctrlKey || metaKey) {
      if (key === 'z') undo()
      else if (key === 'a') leaves.choose(leaves.flat.map((leaf) => leaf.key))
      else return false
      draw()
      return true
    }
    if (isArrow(key)) step(event, ARROWS[key])
    else if (key === 'Escape' && leaves.chosen.size > 0) {
      leaves.choose([])
      draw()
    } else if (ACTS[key]) act(ACTS[key])
    else return false
    return true
  }
  room.addEventListener('keydown', (event) => {
    grid.current = keyOf(event.target) || grid.current
    if (press(event)) event.preventDefault()
  })
}

export function dragging({ room, leaves, draw }: Given): void {
  let held: ReadonlySet<string> = new Set()
  let mark: HTMLElement | null = null
  const unmark = () => {
    mark?.removeAttribute('data-drop')
    mark = null
  }
  room.addEventListener('dragstart', (event) => {
    const key = keyOf(event.target)
    if (!key) return
    held = leaves.chosen.has(key) ? leaves.chosen : new Set([key])
    event.dataTransfer?.setData('text/plain', '')
  })
  room.addEventListener('dragover', (event) => {
    const tile = event.target instanceof Element ? event.target.closest<HTMLElement>('.tile') : null
    if (held.size === 0) return
    event.preventDefault()
    if (!tile) return
    const { left, width } = tile.getBoundingClientRect()
    if (tile !== mark) unmark()
    mark = tile
    tile.dataset['drop'] = event.clientX > left + width / 2 ? 'after' : 'before'
  })
  room.addEventListener('drop', (event) => {
    event.preventDefault()
    const { key, drop } = mark?.dataset ?? {}
    unmark()
    if (key && held.size > 0) leaves.put(held, key, drop === 'after')
    held = new Set()
    draw()
  })
  room.addEventListener('dragend', () => {
    held = new Set()
    unmark()
  })
}
