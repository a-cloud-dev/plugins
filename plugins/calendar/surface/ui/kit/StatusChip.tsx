import type { ReactElement } from 'react'
import { glyph, type LucideIcon } from '../Icon'
import { SIGNAL_BG, SIGNAL_TEXT, type Signal } from '../theme/signal'
import { cn } from '../shadcn/utils'
import { CHIP } from './chip'

export type ChipTone = 'neutral' | 'primary' | 'success' | 'warning' | 'error'

type Props = { label: string; icon?: LucideIcon | ReactElement; tone?: ChipTone; signal?: Signal; outlined?: boolean; title?: string; spaced?: boolean }

const TONES: Record<ChipTone, Signal> = { neutral: 'gray', primary: 'indigo', success: 'green', warning: 'amber', error: 'red' }

export function StatusChip({ label, icon, tone = 'neutral', signal, outlined = false, title, spaced }: Props) {
  const hue = signal ?? TONES[tone]
  const neutral = tone === 'neutral' && !signal
  const leading = icon ? <span className={cn('inline-flex', neutral ? 'text-muted-foreground' : SIGNAL_TEXT[hue])}>{glyph(icon, 14)}</span> : outlined && neutral ? null : <span className={cn('size-2 shrink-0 rounded-full', SIGNAL_BG[hue])} />
  const classes = cn(CHIP, 'max-w-full gap-1.5 bg-muted px-1.5 py-0.5 text-foreground', outlined && 'border border-border bg-transparent', spaced && 'mb-4')
  return (
    <span data-slot="status-chip" title={title} className={classes}>
      {leading}
      <span className="min-w-0">{label}</span>
    </span>
  )
}
