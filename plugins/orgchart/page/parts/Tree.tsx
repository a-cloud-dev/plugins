import { Surface, useEffect, useMemo, useRef, useState, useSurface, useT, type Json } from '@a-cloud/ui'
import type { Chart } from '../shared/chart.ts'
import { partsOf } from '../shared/parts.ts'
import type { Frame } from '../shared/types.ts'

type Props = { chart: Chart; text: string; frame: Frame; at: number | null; onOpen: (seat: number) => void; onMove: (seat: number, lead: number) => Promise<boolean>; onAsk: (type: string, seat: number) => void }

const TEXTS = ['tree', 'tools', 'around', 'openAll', 'closeAll', 'zoomOut', 'zoomIn', 'fit', 'open', 'close', 'show', 'below', 'moveTo', 'moveTo.menu', 'card', 'edit', 'add', 'export']

const isMove = (data: Json): data is { seat: number; lead: number } => typeof data === 'object' && data !== null && 'seat' in data && 'lead' in data

export function Tree({ chart, text, frame, at, onOpen, onMove, onAsk }: Props) {
  const t = useT()
  const surface = useSurface()
  const [isReady, setReady] = useState(false)
  const [turn, setTurn] = useState(0)
  const stamp = useRef(0)
  useEffect(() => {
    if (!isReady) return
    stamp.current += 1
    for (const part of partsOf(text, stamp.current)) surface.send('part', part)
  }, [isReady, text, turn])
  useEffect(() => {
    if (isReady) surface.send('show', at)
  }, [isReady, at])
  const texts = useMemo(() => Object.fromEntries(TEXTS.map((key) => [key, t(`tree.${key}`)])), [t('tree.tree')])
  const hear = ({ type, data }: { type: string; data: Json }) => {
    if (type === 'ready') {
      setReady(true)
      setTurn((count) => count + 1)
    } else if (type === 'move' && isMove(data)) void onMove(data.seat, data.lead)
    else if (typeof data === 'number') {
      if (type === 'open') onOpen(data)
      else onAsk(type, data)
    }
  }
  return <Surface key={frame.id} name="tree" label={t('tree.tree')} height="fill" data={{ texts, part: frame.part, own: frame.own, at }} surface={surface} onMessage={hear} autoFocus={chart.seats.length > 0} />
}
