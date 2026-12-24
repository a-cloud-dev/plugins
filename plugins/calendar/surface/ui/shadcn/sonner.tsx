import type { CSSProperties } from 'react'
import { Toaster as Sonner, type ToasterProps } from 'sonner'

const COLORS = { '--normal-bg': 'var(--color-popover)', '--normal-text': 'var(--color-popover-foreground)', '--normal-border': 'var(--color-border)' } as CSSProperties

export function Toaster(props: ToasterProps) {
  return (
    <Sonner
      className="toaster group"
      style={COLORS}
      toastOptions={{ classNames: { toast: 'rounded-md text-sm shadow-md', cancelButton: 'bg-accent! text-foreground!', description: 'text-muted-foreground' } }}
      {...props}
    />
  )
}
