import type { SurfaceArea } from '@a-cloud/ui/surface'
import type { SurfaceEntry } from '@a-cloud/ui/surface'
import { ClipboardPaste, Copy, PaintBucket, Scissors, SquarePlus, Trash2, type LucideIcon } from 'lucide-react'
import { createContext, use } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { useHost } from './Control.tsx'
import type { Entry } from './ribbon.ts'

const ICONS: ReadonlyMap<LucideIcon | undefined, SurfaceEntry['icon']> = new Map([[Scissors, 'cut'], [Copy, 'copy'], [ClipboardPaste, 'paste'], [SquarePlus, 'slide'], [PaintBucket, 'fill'], [Trash2, 'trash']] as const)

export const AskContext = createContext<SurfaceArea['menu'] | null>(null)

export function useAskedMenu(): (entries: readonly Entry[], at: MouseEvent, label: Words) => Promise<void> {
  const ask = use(AskContext)
  const host = useHost()
  const say = useWords()
  return async (entries, at, label) => {
    const offered = entries.flatMap((entry, index) => {
      if (!('words' in entry) || !('id' in entry)) return []
      const before = entries[index - 1]
      return [{ id: String(index), label: say(entry.words), icon: ICONS.get(entry.icon), checked: entry.on?.(), disabled: host.off(entry.id), separator: before !== undefined && 'line' in before }]
    })
    const picked = await ask?.(offered, { at, label: say(label) })
    const chosen = picked === null || picked === undefined ? undefined : entries[Number(picked)]
    if (chosen && 'id' in chosen) host.run(chosen)
  }
}
