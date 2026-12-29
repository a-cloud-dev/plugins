import { selectionBar, type SurfaceBar } from '@a-cloud/ui/surface'
import type { Area, Cell, Lens, Words } from './types.ts'

export type Chosen = {
  has: (id: number) => boolean
  count: () => number
  toggle: (index: number, cell: Cell, isRange: boolean) => void
  add: (ids: readonly number[]) => void
  clear: () => void
  ids: () => number[]
}

type Wiring = {
  place: HTMLElement
  onChange: () => void
  onRange: (from: number, to: number) => void
  total: () => number
}

function actionsOf(lens: Lens, editable: boolean, words: Words): SurfaceBar['actions'] {
  const download = { id: 'download', label: words.download, icon: 'download' } as const
  if (lens === 'album') return [download, ...(editable ? [{ id: 'drop', label: words.drop, icon: 'close' } as const] : [])]
  return [
    { id: 'gather', label: words.gather, icon: 'plus' },
    lens === 'favourites' ? { id: 'unfavourite', label: words.unfavourite, icon: 'star' } : { id: 'favourite', label: words.favourite, icon: 'star' },
    download,
    ...(lens === 'person' ? [{ id: 'part', label: words.notHere, icon: 'close' } as const] : []),
    lens === 'archive' ? { id: 'unarchive', label: words.unarchive, icon: 'inbox' } : { id: 'archive', label: words.archive, icon: 'archive' },
  ]
}

export function choosing(surface: Area, { place, onChange, onRange, total }: Wiring): Chosen {
  const ids = new Set<number>()
  let anchor: number | undefined
  const now = (): SurfaceBar => ({
    count: ids.size,
    total: total(),
    actions: actionsOf(surface.data.lens, surface.data.editable, surface.data.words),
    onPress: (id) => surface.send(id, [...ids]),
    onAll: () => onRange(0, total()),
    onClear: clear,
  })
  const bar = selectionBar(surface, place, now())
  const changed = () => {
    document.body.classList.toggle('choosing', ids.size > 0)
    bar.update(now())
    onChange()
  }
  function clear() {
    if (ids.size === 0) return
    ids.clear()
    anchor = undefined
    changed()
  }
  return {
    has: (id) => ids.has(id),
    count: () => ids.size,
    toggle: (index, cell, isRange) => {
      if (isRange && anchor !== undefined && anchor !== index) onRange(Math.min(anchor, index), Math.max(anchor, index) + 1)
      else if (!ids.delete(cell.id)) ids.add(cell.id)
      anchor = index
      changed()
    },
    add: (more) => {
      for (const id of more) ids.add(id)
      changed()
    },
    clear,
    ids: () => [...ids],
  }
}
