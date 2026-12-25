import { CheckIcon } from 'lucide-react'
import { cn } from '../shadcn/utils'
import { SIGNAL_BG, type Signal } from '../theme/signal'

type Props = { checked: boolean; label: string; signal: Signal; disabled?: boolean; onChange: () => void }

export function RoundCheck({ checked, label, signal, disabled, onChange }: Props) {
  return (
    <button type="button" role="checkbox" aria-checked={checked} aria-label={label} title={label} disabled={disabled} onClick={onChange} className="group/check flex size-control flex-none cursor-pointer items-center justify-center rounded-md border-0 bg-transparent p-0 outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-default disabled:opacity-60">
      <span className={cn('flex size-4.5 items-center justify-center rounded-full p-0.5', SIGNAL_BG[signal])}>
        <span className={cn('flex size-full items-center justify-center rounded-full', checked ? 'text-background' : 'bg-background text-transparent group-enabled/check:group-hover/check:text-foreground')}>
          <CheckIcon aria-hidden className="size-3" strokeWidth={3} />
        </span>
      </span>
    </button>
  )
}
