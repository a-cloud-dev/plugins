import type { Texts } from './format.ts'
import type { Status } from './types.ts'

export const COLOURS = ['gray', 'blue', 'green', 'amber', 'red', 'violet'] as const

export const READY: Status[] = [
  { text: ':draft', colour: 'gray' },
  { text: ':progress', colour: 'blue' },
  { text: ':review', colour: 'amber' },
  { text: ':done', colour: 'green' },
]

export const statusLabel = (t: Texts, { text }: Status): string => (READY.some((one) => one.text === text) ? t(`status.${text.slice(1)}`) : text)

export const signalOf = ({ colour }: Status) => COLOURS.find((one) => one === colour) ?? 'gray'
