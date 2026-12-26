import { SIGNAL_BG, type Signal } from '../theme/signal'
import { cn } from '../shadcn/utils'

export function Dot({ signal, small }: { signal: Signal; small?: boolean }) {
  return <span aria-hidden="true" className={cn('shrink-0 rounded-full', small ? 'size-1.5' : 'size-2', SIGNAL_BG[signal])} />
}
