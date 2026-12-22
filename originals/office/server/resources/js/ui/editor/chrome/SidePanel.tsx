import { useState, type ReactNode } from 'react'
import { PanelLeftIcon } from 'lucide-react'
import { useMediaQuery } from '@/ui/hooks/useMediaQuery'
import { ToolbarButton } from '@/ui/kit'
import { Sheet, SheetContent, SheetTitle } from '@/ui/shadcn/sheet'

const NARROW_QUERY = '(max-width: 767px)'

export function useNarrow(): boolean {
  return useMediaQuery(NARROW_QUERY)
}

type Props = { label: string; children: ReactNode }

export function SidePanelToggle({ label, open, onOpenChange }: { label: string; open: boolean; onOpenChange: (open: boolean) => void }) {
  return <ToolbarButton label={label} icon={<PanelLeftIcon className="size-4" />} pressed={open} onClick={() => onOpenChange(!open)} />
}

export function SidePanelSheet({ label, open, onOpenChange, children }: Props & { open: boolean; onOpenChange: (open: boolean) => void }) {
  return (
    <Sheet open={open} onOpenChange={onOpenChange}>
      <SheetContent data-testid="side-panel-sheet" aria-describedby={undefined}>
        <SheetTitle className="sr-only">{label}</SheetTitle>
        {children}
      </SheetContent>
    </Sheet>
  )
}

export function useSidePanel() {
  const [open, setOpen] = useState(false)
  return { open, setOpen }
}
