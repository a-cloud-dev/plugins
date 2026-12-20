import type { ReactNode } from 'react'
import { createPortal } from 'react-dom'
import { NAV_SLOT, useSlot } from '@/ui/hooks/slot'
import { useListKeys } from '@/ui/hooks/useListKeys'
import { WikiNav } from './WikiNav'

const ROWS = '[data-keynav] a[href], a[data-slot="row-link"]'

export function WikiShell({ children }: { children: ReactNode }) {
  const slot = useSlot(NAV_SLOT)
  useListKeys(undefined, ROWS)
  return (
    <>
      {slot ? createPortal(<WikiNav />, slot) : null}
      <div className="h-full min-h-0 max-md:pb-20">{children}</div>
    </>
  )
}
