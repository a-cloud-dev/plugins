import { type Corners, isSound, type Point, WHOLE } from './corners.ts'
import type { Shot } from './shot.ts'

export type CutWords = Record<'cut.text' | 'cut.whole' | 'cut.found' | 'cut.done' | 'cancel' | 'corner.0' | 'corner.1' | 'corner.2' | 'corner.3', string>

const SVG = 'http://www.w3.org/2000/svg'
const STEP = 0.005
const MOVES: Record<string, Point> = { ArrowLeft: { x: -1, y: 0 }, ArrowRight: { x: 1, y: 0 }, ArrowUp: { x: 0, y: -1 }, ArrowDown: { x: 0, y: 1 } }

const within = (value: number): number => Math.min(1, Math.max(0, value))

function moved([a, b, c, d]: Corners, at: number, to: Point): Corners {
  const pick = (corner: Point, own: number) => (own === at ? to : corner)
  return [pick(a, 0), pick(b, 1), pick(c, 2), pick(d, 3)]
}

export function cutting(place: HTMLElement, shot: Shot, words: CutWords, onDone: (corners: Corners | null) => void): void {
  const address = URL.createObjectURL(shot.photo)
  const picture = document.createElement('img')
  picture.alt = ''
  picture.draggable = false
  const frame = document.createElement('div')
  frame.className = 'frame'
  const lines = document.createElementNS(SVG, 'svg')
  lines.setAttribute('viewBox', '0 0 1 1')
  lines.setAttribute('preserveAspectRatio', 'none')
  lines.setAttribute('aria-hidden', 'true')
  const line = document.createElementNS(SVG, 'polygon')
  lines.append(line)
  frame.append(picture, lines)
  let corners = shot.corners

  const handles = corners.map((_, at) => {
    const handle = document.createElement('button')
    handle.className = 'handle'
    handle.setAttribute('aria-label', words[at === 0 ? 'corner.0' : at === 1 ? 'corner.1' : at === 2 ? 'corner.2' : 'corner.3'])
    handle.onpointerdown = (event) => {
      event.preventDefault()
      handle.focus()
      handle.setPointerCapture(event.pointerId)
    }
    handle.onpointermove = (event) => {
      if (!handle.hasPointerCapture(event.pointerId)) return
      const { left, top, width, height } = frame.getBoundingClientRect()
      move(at, { x: (event.clientX - left) / width, y: (event.clientY - top) / height })
    }
    handle.onkeydown = (event) => {
      const by = MOVES[event.key]
      const own = corners[at]
      if (!by || !own) return
      event.preventDefault()
      const step = event.shiftKey ? STEP * 5 : STEP
      move(at, { x: own.x + by.x * step, y: own.y + by.y * step })
    }
    frame.append(handle)
    return handle
  })

  const show = () => {
    line.setAttribute('points', corners.map(({ x, y }) => `${x},${y}`).join(' '))
    handles.forEach((handle, at) => {
      handle.style.left = `${(corners[at]?.x ?? 0) * 100}%`
      handle.style.top = `${(corners[at]?.y ?? 0) * 100}%`
    })
  }
  const move = (at: number, { x, y }: Point) => {
    const next = moved(corners, at, { x: within(x), y: within(y) })
    if (!isSound(next)) return
    corners = next
    show()
  }
  const leave = (result: Corners | null) => {
    URL.revokeObjectURL(address)
    onDone(result)
  }
  const button = (word: keyof CutWords, look: string, press: () => void) => {
    const element = document.createElement('button')
    element.className = `ac-button ${look}`
    element.textContent = words[word]
    element.onclick = press
    return element
  }
  const set = (next: Corners) => () => {
    corners = next
    show()
  }
  const text = document.createElement('p')
  text.className = 'hint'
  text.textContent = words['cut.text']
  const room = document.createElement('div')
  room.className = 'room'
  room.append(frame)
  const edges = document.createElement('div')
  edges.className = 'tools'
  edges.append(button('cut.whole', 'ac-text', set(WHOLE)))
  if (shot.found !== WHOLE) edges.append(button('cut.found', 'ac-text', set(shot.found)))
  const bar = document.createElement('div')
  bar.className = 'bar'
  bar.append(button('cancel', '', () => leave(null)), button('cut.done', 'ac-filled', () => leave(corners)))
  picture.onload = () => {
    frame.style.setProperty('--shape', String(picture.naturalWidth / picture.naturalHeight))
    show()
    handles[0]?.focus({ preventScroll: true })
  }
  picture.src = address
  place.replaceChildren(text, room, edges, bar)
}
