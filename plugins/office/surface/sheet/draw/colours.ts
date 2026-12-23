export type Theme = {
  dark: boolean
  paper: string
  ink: string
  grid: string
  head: string
  headInk: string
  headOn: string
  line: string
  tint: string
  desk: string
}

export const LIGHT: Theme = { dark: false, paper: '#ffffff', ink: '#111111', grid: '#e1e1e3', head: '#f6f6f7', headInk: '#5c5c66', headOn: '#d3ebdd', line: '#c9c9cf', tint: '#1d7a4c', desk: '#ebebe8' }
export const DARK: Theme = { dark: true, paper: '#202024', ink: '#ececef', grid: '#36363b', head: '#19191c', headInk: '#a5a5ae', headOn: '#1f4a35', line: '#4a4a52', tint: '#6fd19e', desk: '#17171a' }

type Rgb = readonly [number, number, number]

const parts = (hex: string): Rgb => [1, 3, 5].map((at) => Number.parseInt(hex.slice(at, at + 2), 16)) as unknown as Rgb
const written = (rgb: Rgb): string => `#${rgb.map((part) => Math.round(Math.min(255, Math.max(0, part))).toString(16).padStart(2, '0')).join('')}`

export function light(hex: string): number {
  const [r = 0, g = 0, b = 0] = parts(hex).map((part) => (part / 255 <= 0.04045 ? part / 255 / 12.92 : ((part / 255 + 0.055) / 1.055) ** 2.4))
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}

export function contrast(one: string, other: string): number {
  const [low = 0, high = 0] = [light(one), light(other)].sort((a, b) => a - b)
  return (high + 0.05) / (low + 0.05)
}

const mixed = (from: Rgb, to: Rgb, by: number): Rgb => from.map((part, at) => part + ((to[at] ?? 0) - part) * by) as unknown as Rgb

const readable = new Map<string, string>()

function wanted(colour: string, behind: string): number {
  if (light(behind) > 0.18 || light(colour) > 0.18) return 4.5
  const rgb = parts(colour)
  const most = Math.max(...rgb) - Math.min(...rgb) < 40 ? 12 : 7
  return Math.min(most, Math.max(4.5, contrast(colour, '#ffffff')))
}

export function legible(colour: string, behind: string): string {
  const key = colour + behind
  const least = wanted(colour, behind)
  const known = readable.get(key)
  if (known) return known
  const goal = parts(light(behind) > 0.18 ? '#000000' : '#ffffff')
  let found = colour
  for (let by = 0.1; contrast(found, behind) < least && by <= 1.01; by += 0.1) found = written(mixed(parts(colour), goal, Math.min(by, 1)))
  readable.set(key, found)
  return found
}

const dimmed = new Map<string, string>()

export function fillFor(theme: Theme, colour: string): string {
  if (!theme.dark || light(colour) < 0.3) return colour
  const known = dimmed.get(colour)
  if (known) return known
  const rgb = parts(colour)
  const [least, most] = [Math.min(...rgb), Math.max(...rgb)]
  const grey = most - least < 12
  const paper = parts(theme.paper)
  const found = grey ? written(mixed(paper, [255, 255, 255], ((255 - most) / 255) * 0.5)) : written(mixed(paper, rgb.map((part) => (part - least) * (200 / (most - least))) as unknown as Rgb, 0.34))
  dimmed.set(colour, found)
  return found
}

export const inkFor = (theme: Theme, colour: string | null, behind: string): string => (theme.dark || colour === null ? legible(colour ?? theme.ink, behind) : colour)

export const lineFor = (theme: Theme, colour: string): string => (theme.dark && contrast(colour, theme.paper) < 2 ? theme.headInk : colour)
