import { describe, expect, test } from 'vitest'
import { ENTRY_FILL, ENTRY_PAST } from './entryFill'
import { SIGNALS, SIGNAL_DARK, SIGNAL_LIGHT } from './signal'

type Rgb = readonly [number, number, number]

const READABLE = 4.5
const LIGHT = { background: '#ffffff', foreground: '#1f2023' }
const DARK = { background: '#1d1e21', foreground: '#e6e6e7' }

const rgb = (hex: string): Rgb => [Number.parseInt(hex.slice(1, 3), 16), Number.parseInt(hex.slice(3, 5), 16), Number.parseInt(hex.slice(5, 7), 16)]
const mix = (color: Rgb, into: Rgb, share: number): Rgb => [color[0] * (1 - share) + into[0] * share, color[1] * (1 - share) + into[1] * share, color[2] * (1 - share) + into[2] * share]
const linear = (value: number) => (value / 255 <= 0.04045 ? value / 255 / 12.92 : ((value / 255 + 0.055) / 1.055) ** 2.4)
const luminance = ([red, green, blue]: Rgb) => 0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue)
const shareOf = (classes: string, name: string) => Number(new RegExp(`${name}_(\\d+)%`).exec(classes)?.[1] ?? 0) / 100

function contrast(a: Rgb, b: Rgb): number {
  const [low = 0, high = 0] = [luminance(a), luminance(b)].sort((first, second) => first - second)
  return (high + 0.05) / (low + 0.05)
}

describe('text on a filled event is readable', () => {
  test.each(SIGNALS)('%s in the light theme', (signal) => {
    const classes = ENTRY_FILL[signal]
    const text = classes.includes('text-white') ? '#ffffff' : LIGHT.foreground
    expect(contrast(rgb(text), mix(rgb(SIGNAL_LIGHT[signal]), [0, 0, 0], shareOf(classes, 'black')))).toBeGreaterThanOrEqual(READABLE)
  })

  test.each(SIGNALS)('%s in the dark theme', (signal) => {
    expect(ENTRY_FILL[signal]).toContain('dark:text-background')
    expect(contrast(rgb(DARK.background), rgb(SIGNAL_DARK[signal]))).toBeGreaterThanOrEqual(READABLE)
  })

  test.each(SIGNALS)('%s when it is over', (signal) => {
    const share = shareOf(ENTRY_PAST, '--background\\)')
    expect(contrast(rgb(LIGHT.foreground), mix(rgb(SIGNAL_LIGHT[signal]), rgb(LIGHT.background), share))).toBeGreaterThanOrEqual(READABLE)
    expect(contrast(rgb(DARK.foreground), mix(rgb(SIGNAL_DARK[signal]), rgb(DARK.background), share))).toBeGreaterThanOrEqual(READABLE)
  })
})
