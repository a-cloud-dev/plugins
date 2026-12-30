import type { Measure } from '../model/layout.ts'

const AT = 100
const MOST = 30_000
export const SANS = 'Inter, system-ui, sans-serif'
export const MONO = 'ui-monospace, "SF Mono", Menlo, Consolas, monospace'

export const fontOf = (size: number, isMono: boolean, weight = 400): string => `${weight} ${size}px ${isMono ? MONO : SANS}`

export function measurer(): Measure {
  const pen = document.createElement('canvas').getContext('2d')
  const known = new Map<string, number>()
  return (text, size, isMono) => {
    const key = isMono ? `m${text}` : `s${text}`
    let width = known.get(key)
    if (width === undefined) {
      if (pen) pen.font = fontOf(AT, isMono)
      width = pen?.measureText(text).width ?? text.length * AT * 0.5
      if (known.size > MOST) known.clear()
      known.set(key, width)
    }
    return (width * size) / AT
  }
}
