import type { ReactNode } from 'react'

type Props = { open: boolean; floating: boolean; label: string; onClose: () => void; children: ReactNode }

export function SideColumn({ open, floating, label, onClose, children }: Props) {
  if (!open) return null
  const column = (
    <aside aria-label={label} className="scroll-thin h-full w-60 shrink-0 overflow-y-auto border-r border-border bg-background p-2">
      {children}
    </aside>
  )
  if (!floating) return column
  return (
    <div className="fixed inset-0 top-11 z-30 flex" onKeyDown={(event) => event.key === 'Escape' && onClose()}>
      {column}
      <button type="button" data-slot="side-shade" aria-label={label} className="flex-1 bg-black/30" onClick={onClose} />
    </div>
  )
}
