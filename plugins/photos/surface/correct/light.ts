export type Light = { bright: number; contrast: number; colour: number; warmth: number }
export type Knob = keyof Light

export const PLAIN: Light = { bright: 0, contrast: 0, colour: 0, warmth: 0 }
export const KNOBS: readonly Knob[] = ['bright', 'contrast', 'colour', 'warmth']
const WARMEST = 0.35
const ROWS = 256

export const isPlain = (light: Light): boolean => KNOBS.every((knob) => light[knob] === 0)

export function curveOf({ bright, contrast }: Light, warmth: number): Uint8ClampedArray {
  const power = 2 ** -(bright + warmth * WARMEST)
  return Uint8ClampedArray.from({ length: 256 }, (_, value) => {
    const lit = (value / 255) ** power
    const bent = lit * lit * (3 - 2 * lit)
    return (lit + contrast * (bent - lit)) * 255
  })
}

export function light(colours: Uint8ClampedArray, wanted: Light, into: Uint8ClampedArray = colours): void {
  const [reds, greens, blues] = [curveOf(wanted, wanted.warmth), curveOf(wanted, 0), curveOf(wanted, -wanted.warmth)]
  const strength = 1 + wanted.colour
  for (let at = 0; at < colours.length; at += 4) {
    const red = reds[colours[at] ?? 0] ?? 0
    const green = greens[colours[at + 1] ?? 0] ?? 0
    const blue = blues[colours[at + 2] ?? 0] ?? 0
    const grey = 0.299 * red + 0.587 * green + 0.114 * blue
    into[at] = grey + (red - grey) * strength
    into[at + 1] = grey + (green - grey) * strength
    into[at + 2] = grey + (blue - grey) * strength
    into[at + 3] = colours[at + 3] ?? 255
  }
}

export function lightAll(canvas: HTMLCanvasElement, wanted: Light): void {
  const brush = canvas.getContext('2d')
  if (!brush || isPlain(wanted)) return
  for (let top = 0; top < canvas.height; top += ROWS) {
    const rows = brush.getImageData(0, top, canvas.width, Math.min(ROWS, canvas.height - top))
    light(rows.data, wanted)
    brush.putImageData(rows, 0, top)
  }
}
