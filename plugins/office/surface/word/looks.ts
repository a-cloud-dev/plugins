import type { CSSProperties } from 'react'
import type { Style } from './model.ts'

const LEAST = 11
const SOFTER = 0.75

export function lookOf({ look }: Style, dark: boolean, most: number): CSSProperties {
  const { color } = look
  return {
    fontFamily: `"${look.font}", Inter, system-ui, sans-serif`,
    fontSize: Math.min(most, Math.max(LEAST, look.size * SOFTER + 4)),
    fontWeight: look.bold ? 700 : 400,
    fontStyle: look.italic ? 'italic' : undefined,
    textDecoration: look.underline === 'none' ? undefined : 'underline',
    textTransform: look.caps ? 'uppercase' : undefined,
    fontVariantCaps: look.smallCaps ? 'small-caps' : undefined,
    color: color ? (dark ? `color-mix(in srgb, ${color} 30%, #fff)` : color) : undefined,
  }
}
