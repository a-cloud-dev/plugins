export type Words = { x: number; y: number; size: number; text: string; bold?: boolean; colour: string; align?: 'middle' | 'end' }
export type Box = { x: number; y: number; width: number; height: number; round: number; fill: string; line: string; dashed?: boolean }
export type Pen = {
  box: (box: Box) => void
  bar: (x: number, y: number, width: number, height: number, colour: string) => void
  lines: (parts: number[][], width: number, colour: string) => void
  words: (words: Words) => void
}

export const FAMILY = 'Inter, sans-serif'
export const weightOf = (bold = false): number => (bold ? 600 : 400)

const measuring = document.createElement('canvas').getContext('2d')

export function wide(text: string, size: number, bold = false): number {
  if (!measuring) return text.length * size * 0.6
  measuring.font = `${weightOf(bold)} 100px ${FAMILY}`
  return (measuring.measureText(text).width * size) / 100
}

const parts = new Intl.Segmenter()

export function cut(text: string, size: number, most: number, bold = false): string {
  if (wide(text, size, bold) <= most) return text
  const signs = [...parts.segment(text)].map(({ segment }) => segment)
  let [least, end] = [0, signs.length]
  while (least < end) {
    const middle = Math.ceil((least + end) / 2)
    if (wide(`${signs.slice(0, middle).join('').trimEnd()}…`, size, bold) <= most) least = middle
    else end = middle - 1
  }
  return `${signs.slice(0, least).join('').trimEnd()}…`
}

const SVG = 'http://www.w3.org/2000/svg'

function made(name: string, to: Element, values: Record<string, string | number>): Element {
  const element = document.createElementNS(SVG, name)
  for (const [key, value] of Object.entries(values)) element.setAttribute(key, String(value))
  to.append(element)
  return element
}

const round = (value: number) => Math.round(value * 100) / 100

export function svgPen(width: number, height: number): { pen: Pen; element: SVGSVGElement } {
  const element = document.createElementNS(SVG, 'svg')
  element.setAttribute('viewBox', `0 0 ${width} ${height}`)
  const anchors = { middle: 'middle', end: 'end' }
  const pen: Pen = {
    box: (box) => void made('rect', element, { x: round(box.x), y: round(box.y), width: round(box.width), height: round(box.height), rx: round(box.round), fill: box.fill, stroke: box.line, 'stroke-width': 0.6, ...(box.dashed ? { 'stroke-dasharray': '3 2' } : {}) }),
    bar: (x, y, wideness, highness, fill) => void made('rect', element, { x: round(x), y: round(y), width: round(wideness), height: round(highness), fill }),
    lines: (all, thick, stroke) => void made('path', element, { d: all.map(([x = 0, y = 0, toX = 0, toY = 0]) => `M${round(x)} ${round(y)}L${round(toX)} ${round(toY)}`).join(''), fill: 'none', stroke, 'stroke-width': round(thick) }),
    words: ({ x, y, size, text, bold, colour, align }) => {
      made('text', element, { x: round(x), y: round(y), 'font-size': round(size), 'font-weight': weightOf(bold), 'font-family': FAMILY, fill: colour, ...(align ? { 'text-anchor': anchors[align] } : {}) }).textContent = text
    },
  }
  return { pen, element }
}

export function canvasPen(context: CanvasRenderingContext2D): Pen {
  const stroke = (colour: string, thick: number) => Object.assign(context, { strokeStyle: colour, lineWidth: thick })
  return {
    box: (box) => {
      context.beginPath()
      context.roundRect(box.x, box.y, box.width, box.height, box.round)
      context.fillStyle = box.fill
      context.fill()
      stroke(box.line, 0.6)
      context.setLineDash(box.dashed ? [3, 2] : [])
      context.stroke()
      context.setLineDash([])
    },
    bar: (x, y, width, height, colour) => {
      context.fillStyle = colour
      context.fillRect(x, y, width, height)
    },
    lines: (all, thick, colour) => {
      stroke(colour, thick)
      context.beginPath()
      for (const [x = 0, y = 0, toX = 0, toY = 0] of all) {
        context.moveTo(x, y)
        context.lineTo(toX, toY)
      }
      context.stroke()
    },
    words: ({ x, y, size, text, bold, colour, align }) => {
      context.font = `${weightOf(bold)} ${size}px ${FAMILY}`
      context.fillStyle = colour
      context.textAlign = align === 'middle' ? 'center' : align === 'end' ? 'right' : 'left'
      context.fillText(text, x, y)
    },
  }
}
