import { useFormat, useT, type useSurface } from '@a-cloud/ui'
import type { Row } from '../generated.ts'
import type { Quickly } from './Quick.tsx'
import type { Queue } from './useQueue.ts'
import type { Browsing } from './useShelf.ts'

type Given = { row: Row | undefined; browsing: Browsing; queue: Queue; surface: ReturnType<typeof useSurface>; onQuick: (field: Quickly) => void }
type Key = { keys: string; label: string; press: () => void }

const QUICK: [string, Quickly][] = [['s', 'sender'], ['y', 'kind'], ['d', 'date'], ['a', 'amount'], ['n', 'number'], ['t', 'tags']]

export function useKeys({ row, browsing, queue, surface, onQuick }: Given): Key[] {
  const t = useT()
  const { fill } = useFormat()
  const { chosen, setChosen } = browsing
  if (!row) return []
  const id = String(row.id)
  const pick = () => setChosen(chosen.includes(id) ? chosen.filter((one) => one !== id) : [...chosen, id])
  return [
    { keys: 'enter', label: t('confirm.all'), press: () => void queue.confirm() },
    { keys: 'mod+enter', label: t('confirm.all'), press: () => void queue.confirm() },
    { keys: 'e', label: t('aside'), press: () => void queue.setAside() },
    { keys: 'mod+z', label: t('undo'), press: () => void queue.takeBack() },
    { keys: 'j', label: t('key.next'), press: () => queue.step(1) },
    { keys: 'k', label: t('key.previous'), press: () => queue.step(-1) },
    { keys: 'x', label: t('key.pick'), press: pick },
    ...QUICK.map(([keys, field]) => ({ keys, label: fill('key.set', { name: t(field) }), press: () => onQuick(field) })),
    { keys: ']', label: t('paper.on'), press: () => surface.send('on') },
    { keys: '[', label: t('paper.back'), press: () => surface.send('back') },
    { keys: '+', label: t('paper.closer'), press: () => surface.send('closer') },
    { keys: '_', label: t('paper.wider'), press: () => surface.send('wider') },
  ]
}
