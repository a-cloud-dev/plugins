import { useState } from '@a-cloud/ui'
import type { Managing } from './Managing.tsx'
import type { Shown } from './Overlay.tsx'
import { PANELS, type Beside } from './useBeside.tsx'

export type Windows = {
  managing: Managing | null
  manage: (managing: Managing | null) => void
  overlay: Shown | null
  lay: (shown: Shown | null) => void
  isPrinting: boolean
  setPrinting: (isPrinting: boolean) => void
  run: (what: string) => void
}

export function useWindows({ toggle }: Pick<Beside, 'toggle'>): Windows {
  const [managing, manage] = useState<Managing | null>(null)
  const [overlay, lay] = useState<Shown | null>(null)
  const [isPrinting, setPrinting] = useState(false)
  const run = (what: string) => {
    const panel = PANELS.find((one) => one === what)
    if (panel) return toggle(panel)
    if (what === 'calendar') return manage({ what: 'create', calendar: null })
    if (what === 'goto') return lay({ kind: what })
    if (what === 'print') setPrinting(true)
  }
  return { managing, manage, overlay, lay, isPrinting, setPrinting, run }
}
