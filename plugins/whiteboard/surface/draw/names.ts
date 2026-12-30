const COLOUR = /^(?:[a-z]{3,30}|(?:rgb|hsl)a?\([\d\s.,%/a-z]{1,60}\))$/i
const PARTS = /^rgba?\(\s*(\d{1,3})\s*[,\s]\s*(\d{1,3})\s*[,\s]\s*(\d{1,3})\s*(?:[,/]\s*([\d.]+)(%?)\s*)?\)$/i
const TRIES = ['#000000', '#ffffff']
let probe: CanvasRenderingContext2D | null | undefined

const two = (value: number): string => Math.max(0, Math.min(255, Math.round(value))).toString(16).padStart(2, '0')

function fromParts(value: string): string | null {
  const [, r, g, b, alpha, percent] = PARTS.exec(value) ?? []
  if (r === undefined || g === undefined || b === undefined) return null
  const seen = alpha === undefined ? '' : two(Number(alpha) * (percent === '%' ? 2.55 : 255))
  return `#${two(Number(r))}${two(Number(g))}${two(Number(b))}${seen === 'ff' ? '' : seen}`
}

function fromCanvas(value: string): string | null {
  if (typeof document === 'undefined') return null
  probe ??= document.createElement('canvas').getContext('2d')
  const [first, second] = TRIES.map((before) => {
    if (!probe) return null
    probe.fillStyle = before
    probe.fillStyle = value
    return typeof probe.fillStyle === 'string' ? probe.fillStyle : null
  })
  return first && first === second ? first : null
}

export function hexOf(value: unknown): unknown {
  if (typeof value !== 'string' || !COLOUR.test(value) || value === 'transparent') return value
  const known = fromParts(value) ?? fromCanvas(value)
  return known === null || known.startsWith('#') ? (known ?? value) : (fromParts(known) ?? value)
}
