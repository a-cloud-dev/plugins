import { moveFocus, useKeyMap } from '@/ui/hooks/useHotkeys'
import { useScope } from '../state/context'

const ITEM = '[data-issue]'

export function useCursor(keys: string[], selected: string | null): void {
  const { open } = useScope()
  const step = (delta: number) => {
    const moved = moveFocus(ITEM, delta, selected === null ? null : `${ITEM}[data-issue="${selected.replace(/["\\]/g, '')}"]`)
    const at = selected === null ? -1 : keys.indexOf(selected)
    const next = moved?.dataset.issue ?? keys[delta > 0 ? Math.min(at + 1, keys.length - 1) : Math.max(at - 1, 0)]
    if (next && (selected !== null || !moved)) open(next)
  }
  useKeyMap({
    j: () => step(1),
    k: () => step(-1),
    ...(selected === null ? {} : { Escape: () => open(null) }),
  })
}
