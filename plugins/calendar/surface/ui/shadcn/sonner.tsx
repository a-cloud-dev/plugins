import { Toaster as Sonner, type ToasterProps } from 'sonner'

export function Toaster(props: ToasterProps) {
  return (
    <Sonner
      className="toaster group"
      toastOptions={{ classNames: { toast: 'rounded-md border border-border bg-popover text-popover-foreground text-sm shadow-md', actionButton: 'bg-primary text-primary-foreground', description: 'text-muted-foreground' } }}
      {...props}
    />
  )
}
