import type { CSSProperties } from 'react'
import type { Signal } from './signal'

export const ENTRY_FILL: Record<Signal, string> = {
  gray: 'bg-[color-mix(in_srgb,var(--entry),black_20%)] text-white dark:bg-(--entry) dark:text-background',
  amber: 'bg-(--entry) text-foreground dark:text-background',
  indigo: 'bg-(--entry) text-white dark:text-background',
  green: 'bg-[color-mix(in_srgb,var(--entry),black_20%)] text-white dark:bg-(--entry) dark:text-background',
  blue: 'bg-[color-mix(in_srgb,var(--entry),black_10%)] text-white dark:bg-(--entry) dark:text-background',
  red: 'bg-[color-mix(in_srgb,var(--entry),black_10%)] text-white dark:bg-(--entry) dark:text-background',
  violet: 'bg-(--entry) text-white dark:text-background',
  orange: 'bg-[color-mix(in_srgb,var(--entry),black_20%)] text-white dark:bg-(--entry) dark:text-background',
  teal: 'bg-[color-mix(in_srgb,var(--entry),black_20%)] text-white dark:bg-(--entry) dark:text-background',
  pink: 'bg-[color-mix(in_srgb,var(--entry),black_10%)] text-white dark:bg-(--entry) dark:text-background',
}

export const ENTRY_PAST = 'bg-[color-mix(in_srgb,var(--entry),var(--background)_70%)] text-foreground'

export function entryColor(signal: Signal): CSSProperties {
  return { '--entry': `var(--signal-${signal})` } as CSSProperties
}
