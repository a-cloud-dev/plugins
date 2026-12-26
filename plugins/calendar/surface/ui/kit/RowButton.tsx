import type { ComponentProps } from 'react'
import { cn } from '../shadcn/utils'

export function RowButton({ className, type = 'button', ...rest }: ComponentProps<'button'>) {
  return <button type={type} data-slot="row-button" className={cn('flex min-h-control w-full min-w-0 cursor-pointer items-center gap-2 rounded-sm px-1 text-left text-sm text-foreground outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring/40', className)} {...rest} />
}
