import { CLEAR, INK } from '../model/thing.ts'

type Tone = readonly [hue: number, saturation: number, light: number]
const cache = new Map<string, string>()

export function rgb(hex: string): readonly [number, number, number] {
  const full = hex.length === 4 ? [...hex.slice(1)].map((letter) => letter + letter).join('') : hex.slice(1, 7)
  const value = Number.parseInt(full, 16) || 0
  return [(value >> 16) & 255, (value >> 8) & 255, value & 255]
}

function toneOf(hex: string): Tone {
  const [r, g, b] = rgb(hex).map((part) => part / 255)
  if (r === undefined || g === undefined || b === undefined) return [0, 0, 0]
  const [most, least] = [Math.max(r, g, b), Math.min(r, g, b)]
  const light = (most + least) / 2
  const wide = most - least
  if (wide === 0) return [0, 0, light]
  const hue = most === r ? ((g - b) / wide + 6) % 6 : most === g ? (b - r) / wide + 2 : (r - g) / wide + 4
  return [hue * 60, wide / (1 - Math.abs(2 * light - 1)), light]
}

const shown = ([hue, saturation, light]: Tone): string => `hsl(${hue.toFixed(0)} ${(saturation * 100).toFixed(0)}% ${(light * 100).toFixed(0)}%)`

function kept(key: string, make: () => string): string {
  const known = cache.get(key)
  if (known) return known
  const made = make()
  if (cache.size > 2000) cache.clear()
  cache.set(key, made)
  return made
}

export function onPaper(hex: string, isDark: boolean): string {
  if (!isDark || hex === CLEAR) return hex
  return kept(`i${hex}`, () => {
    const [hue, saturation, light] = toneOf(hex)
    return light >= 0.62 ? hex : shown([hue, saturation, Math.max(0.62, 1 - light)])
  })
}

export function paper(hex: string, isDark: boolean): string {
  if (!isDark) return hex
  return kept(`p${hex}`, () => {
    const [hue, saturation] = toneOf(hex)
    return shown([hue === 0 ? 225 : hue, Math.min(0.12, saturation === 0 ? 0.08 : saturation), 0.1])
  })
}

export function isBright(hex: string): boolean {
  const [r, g, b] = rgb(hex)
  return 0.299 * r + 0.587 * g + 0.114 * b > 140
}

export function inkOn(ink: string, fill: string, isDark: boolean): string {
  if (fill === CLEAR) return onPaper(ink, isDark)
  return ink === INK && !isBright(fill) ? '#ffffff' : ink
}
