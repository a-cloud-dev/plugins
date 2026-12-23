import { useRef, useState, type ReactElement, type ReactNode } from 'react'
import { Tooltip as Root, TooltipContent, TooltipTrigger } from '../shadcn/tooltip'

type Props = { label: ReactNode; shortcut?: string; children: ReactElement; placement?: 'top' | 'bottom' | 'left' | 'right'; align?: 'start' | 'center' | 'end' }

export function Tooltip({ label, shortcut, children, placement = 'bottom', align = 'center' }: Props) {
  const [open, setOpen] = useState(false)
  const trigger = useRef<HTMLButtonElement>(null)
  const change = (next: boolean) => {
    const element = trigger.current
    const wanted = element !== null && (element.matches(':hover') || element.matches(':focus-visible'))
    setOpen(next && wanted)
  }
  return (
    <Root open={open} onOpenChange={change}>
      <TooltipTrigger ref={trigger} asChild>
        {children}
      </TooltipTrigger>
      <TooltipContent side={placement} align={align}>
        {label}
        {shortcut ? <kbd className="font-sans text-xs opacity-70">{shortcut}</kbd> : null}
      </TooltipContent>
    </Root>
  )
}
