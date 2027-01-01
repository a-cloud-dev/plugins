import { chartOf, type Columns } from '../../page/shared/chart.ts'
import { cameraOf, type Camera } from './camera.ts'
import { cardsIn, stripe, type Cards } from './cards.ts'
import type { Area, Board } from './kinds.ts'
import { layout } from './layout.ts'
import { drawLines, type Look } from './lines.ts'
import { toolsIn } from './tools.ts'

export type Stage = { surface: Area; view: HTMLElement; world: HTMLElement; board: Board; camera: Camera; cards: Cards; soon: () => void; paint: () => void }

const NOTHING: Columns = { ids: [], leads: [], seconds: [], names: [], titles: [], departments: [], places: [], roles: [], words: [], mine: [], total: 0, stamp: 0 }

const add = <Name extends keyof HTMLElementTagNameMap>(name: Name, className: string, to: HTMLElement) => {
  const element = document.createElement(name)
  element.className = className
  to.append(element)
  return element
}

function lookOf(view: HTMLElement): Look {
  const probe = add('i', '', view)
  const known = new Map<string, string>()
  const read = (colour: string) => {
    probe.style.color = colour
    return getComputedStyle(probe).color
  }
  const stripeOf = (department: string) => {
    const colour = known.get(department) ?? read(stripe(department))
    known.set(department, colour)
    return colour
  }
  return { line: read('color-mix(in srgb, var(--muted-foreground) 55%, transparent)'), card: read('color-mix(in srgb, var(--muted-foreground) 28%, var(--background))'), strong: read('var(--primary)'), stripe: stripeOf }
}

function boardOf(surface: Area): Board {
  const open = new Set<number>()
  return { chart: chartOf(NOTHING), open, around: null, tops: [], drawing: layout([], open), focus: null, chosen: surface.data.at, before: open }
}

export function stageOf(surface: Area, onTool: (id: string) => void): Stage {
  const view = add('div', 'view', document.body)
  view.setAttribute('role', 'tree')
  view.setAttribute('aria-label', surface.data.texts.tree ?? '')
  const canvas = add('canvas', '', view)
  const world = add('div', 'world', view)
  world.setAttribute('role', 'none')
  const board = boardOf(surface)
  let look = lookOf(view)
  let frame = 0
  const paint = () => {
    frame = 0
    world.style.transform = `translate(${camera.x}px, ${camera.y}px) scale(${camera.scale})`
    cards.draw(board, camera, surface.data.texts)
    drawLines(canvas, camera, board.drawing, look, board.chosen === null ? undefined : board.drawing.at.get(board.chosen))
    tools.tell(camera.scale, board.around !== null)
  }
  const soon = () => {
    if (frame === 0) frame = requestAnimationFrame(paint)
  }
  const camera = cameraOf(view, () => board.drawing, soon)
  const cards = cardsIn(world)
  const tools = toolsIn(document.body, surface.data.texts, onTool)
  surface.onTheme(() => {
    look = lookOf(view)
    cards.clear()
    soon()
  })
  return { surface, view, world, board, camera, cards, soon, paint }
}
