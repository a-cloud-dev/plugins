import type { Signal } from '@a-cloud/ui'
import type { Texts } from './format.ts'

const HEX: Record<Signal, string> = {
  blue: '#427bfa',
  gray: '#6b7280',
  amber: '#d97706',
  indigo: '#6366f1',
  green: '#16a34a',
  red: '#dc2626',
  violet: '#8b5cf6',
  orange: '#ea580c',
  teal: '#0d9488',
  pink: '#db2777',
}

const parts = (hex: string): number[] => [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16))
const far = (one: number[], other: number[]): number => one.reduce((sum, part, at) => sum + (part - (other[at] ?? 0)) ** 2, 0)

export const hexOf = (signal: Signal): string => HEX[signal]

export const asHex = (value: string): string => (/^#[0-9a-f]{6}/i.test(value) ? value.slice(0, 7) : HEX.blue)

export const colours = (t: Texts) => (Object.keys(HEX) as Signal[]).map((value) => ({ value, label: t(`colour.${value}`) }))

export function signalOf(value: string): Signal {
  const wanted = parts(asHex(value))
  const [nearest] = (Object.keys(HEX) as Signal[]).sort((one, other) => far(parts(HEX[one]), wanted) - far(parts(HEX[other]), wanted))
  return nearest ?? 'blue'
}
