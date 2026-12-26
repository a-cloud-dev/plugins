import { cn } from '../cn'
import { ENTRY_FILL, ENTRY_PAST } from '../theme/entryFill'
import type { Item } from './items'

export const OUTLINE = 'border border-(--entry) bg-background text-foreground'
const HATCHED = 'bg-[repeating-linear-gradient(135deg,color-mix(in_srgb,var(--entry),transparent_75%)_0_4px,transparent_4px_9px)]'

export function lookOf({ entry, isPast }: Pick<Item, 'entry' | 'isPast'>): string {
  if (entry.declined) return cn(OUTLINE, 'text-muted-foreground line-through')
  if (entry.state === 'unanswered') return cn(OUTLINE, isPast && 'text-muted-foreground')
  if (entry.state === 'tentative') return cn(OUTLINE, HATCHED, isPast && 'text-muted-foreground')
  return isPast ? ENTRY_PAST : ENTRY_FILL[entry.color]
}

export function chipClass(item: Item, selected: boolean, dragging = false): string {
  return cn(
    'absolute box-border cursor-pointer overflow-hidden rounded-sm ring-1 ring-background outline-none hover:z-9 hover:brightness-95 focus-visible:z-9 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-1 focus-visible:ring-offset-background',
    lookOf(item),
    selected && 'z-3 shadow-md ring-2 ring-primary ring-offset-1 ring-offset-background',
    dragging && 'opacity-40',
  )
}
