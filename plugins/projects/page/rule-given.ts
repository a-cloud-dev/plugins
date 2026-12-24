import type { Config } from './types.ts'

export type Linking = { kind: string; key: string }
export type Making = { typeId: number; summary: string; description: string; tie: string }
export type Spending = { minutes: number; note: string }
export type Filling = { field: number; value: string | number | string[] | null }

function read<T extends object>(argument: string, start: T): T {
  try {
    return { ...start, ...(JSON.parse(argument) as Partial<T>) }
  } catch {
    return start
  }
}

export const linkOf = (argument: string) => read<Linking>(argument, { kind: 'relates', key: '' })
export const makingOf = (argument: string) => read<Making>(argument, { typeId: 0, summary: '', description: '', tie: '' })
export const spendingOf = (argument: string) => read<Spending>(argument, { minutes: 0, note: '' })
export const valueOf = (argument: string) => read<Filling>(argument, { field: 0, value: null })

export function firstGiven(kind: string, config: Config): string | null {
  const type = config.types.find((entry) => entry.level === 1)
  if (kind === 'link') return JSON.stringify(linkOf(''))
  if (kind === 'create') return JSON.stringify({ ...makingOf(''), typeId: type?.id ?? 0, tie: 'relates' })
  if (kind === 'log') return JSON.stringify({ ...spendingOf(''), minutes: 30 })
  if (kind === 'value') return JSON.stringify({ ...valueOf(''), field: config.fields[0]?.id ?? 0 })
  return null
}

export function isGiven(kind: string, argument: string): boolean | null {
  if (kind === 'link') return linkOf(argument).key.trim() !== ''
  if (kind === 'create') return makingOf(argument).typeId > 0 && makingOf(argument).summary.trim() !== ''
  if (kind === 'log') return spendingOf(argument).minutes > 0
  if (kind === 'value') return valueOf(argument).field > 0
  return null
}
