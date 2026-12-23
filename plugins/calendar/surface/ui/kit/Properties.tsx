import type { ReactNode } from 'react'
import { cn } from '../shadcn/utils'

export function Properties({ children, label, top }: { children: ReactNode; label?: string; top?: boolean }) {
  return (
    <dl aria-label={label} data-slot="properties" className={cn('grid grid-cols-[minmax(6rem,8rem)_1fr] gap-x-2 gap-y-1 max-sm:grid-cols-1', top ? 'items-start' : 'items-center')}>
      {children}
    </dl>
  )
}

export function Property({ label, children }: { label: ReactNode; children: ReactNode }) {
  return (
    <>
      <dt className="flex min-h-control items-center text-sm leading-tight text-muted-foreground max-sm:min-h-dense max-sm:pt-2">{label}</dt>
      <dd className="m-0 flex min-h-control min-w-0 items-center text-sm">{children}</dd>
    </>
  )
}
