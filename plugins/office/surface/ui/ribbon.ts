import type { LucideIcon } from 'lucide-react'
import type { ReactNode } from 'react'
import type { Words } from '../core/words.ts'

export type Params = Record<string, unknown>

export type Action = {
  id: string
  params?: Params
  words: Words
  icon?: LucideIcon
  on?: () => boolean
  picture?: ReactNode
}

export type Control =
  | ({ kind: 'button' } & Action)
  | ({ kind: 'menu'; items: readonly Entry[]; main?: boolean } & Action)
  | { kind: 'own'; key: string; words: Words; icon?: LucideIcon; draw: () => ReactNode }

export type Entry = Action | { line: true } | { heading: Words } | { draw: (close: () => void) => ReactNode; key: string; offers?: readonly Action[] }

export type Block = { big: Control } | { stack: readonly Control[] } | { rows: readonly (readonly Control[])[] } | { wide: Control }

export type Group = { key: string; words: Words; icon: LucideIcon; blocks: readonly Block[]; dialog?: Action }

export type Tab = { key: string; words: Words; groups: readonly Group[]; context?: boolean }

export type Host = {
  back: () => void
  run: (action: Action) => void
  off: (id: string) => boolean
  keys: (id: string) => string | null
}

export const button = (id: string, words: Words, icon: LucideIcon, more: Partial<Action> = {}): Control => ({ kind: 'button', id, words, icon, ...more })

export const menu = (id: string, words: Words, icon: LucideIcon, items: readonly Entry[], more: Partial<Action & { main: boolean }> = {}): Control => ({ kind: 'menu', id, words, icon, items, ...more })

export const controlsOf = (block: Block): readonly Control[] => {
  if ('big' in block) return [block.big]
  if ('wide' in block) return [block.wide]
  return 'stack' in block ? block.stack : block.rows.flat()
}

export function parted(items: readonly Entry[]): { heading?: Words; items: Entry[] }[] {
  const parts: { heading?: Words; items: Entry[] }[] = [{ items: [] }]
  for (const item of items) {
    if ('heading' in item) parts.push({ heading: item.heading, items: [] })
    else if ('line' in item && parts.at(-1)?.heading) parts.push({ items: [item] })
    else parts.at(-1)?.items.push(item)
  }
  return parts.filter(({ items: held }) => held.length > 0)
}
