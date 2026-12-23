import type { Signature } from './host.ts'

const rounded = (value: number): number => Math.round(value * 10) / 10

export function textOf(signature: Exclude<Signature, null>): string {
  if ('text' in signature) return JSON.stringify(signature)
  const { strokes, wide, high } = signature
  return JSON.stringify({ strokes: strokes.map((stroke) => stroke.map((point) => point.map(rounded))), wide: rounded(wide), high: rounded(high) })
}

export function drawnOf(text: string | null): Signature {
  if (!text) return null
  try {
    const held = JSON.parse(text) as Exclude<Signature, null>
    return 'text' in held || Array.isArray(held.strokes) ? held : null
  } catch {
    return null
  }
}
