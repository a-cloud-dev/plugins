import type { ComponentProps } from 'react'
import { ChevronRightIcon } from 'lucide-react'
import { IconButton } from './Button'
import { cn } from './shadcn/utils'

type ExpandProps = Omit<ComponentProps<typeof IconButton>, 'icon' | 'className' | 'small'> & { open: boolean; dense?: boolean }

export function ExpandButton({ open, dense = false, ...rest }: ExpandProps) {
  return <IconButton small icon={ChevronRightIcon} aria-expanded={open} className={cn('transition-transform duration-100', dense && 'size-5 text-subtle', open && 'rotate-90')} {...rest} />
}
