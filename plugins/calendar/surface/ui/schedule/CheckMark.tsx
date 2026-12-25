import { CheckIcon } from 'lucide-react'
import { cn } from '../cn'

export function CheckMark({ check, className }: { check: 'open' | 'done'; className?: string }) {
  return (
    <span data-check={check} aria-hidden className={cn('relative inline-flex size-3.5 flex-none cursor-pointer items-center justify-center rounded-full border-[1.5px] border-current align-[-2px] after:absolute after:-inset-1.5 hover:bg-current/20', className)}>
      {check === 'done' ? <CheckIcon className="size-2.5" strokeWidth={4} /> : null}
    </span>
  )
}
