export const SIGNALS = ['gray', 'amber', 'indigo', 'green', 'blue', 'red', 'violet', 'orange', 'teal', 'pink'] as const

export type Signal = (typeof SIGNALS)[number]

export type SignalColors = Record<Signal, string>

export const SIGNAL_LIGHT: SignalColors = {
  gray: '#8b8d93',
  amber: '#d4940f',
  indigo: '#5e6ad2',
  green: '#3d9a5b',
  blue: '#3b7bd4',
  red: '#d4544e',
  violet: '#8a5cc6',
  orange: '#dc7633',
  teal: '#2e9a92',
  pink: '#c65a8c',
}

export const LABEL_SIGNALS: readonly Signal[] = ['blue', 'green', 'amber', 'violet', 'pink', 'teal', 'orange', 'red']

export function signalOf(name: string, from: readonly Signal[]): Signal {
  let hash = 0
  for (const char of name) hash = (hash * 31 + (char.codePointAt(0) ?? 0)) >>> 0
  return from[hash % from.length] ?? 'gray'
}
