import { ListColumn, useNarrow, useT } from '@a-cloud/ui'
import { Area, type Current, type Relay } from '../room/Area.tsx'
import type { CallLine, Frame, NoticeLine } from '../generated.ts'
import type { Act } from './act.ts'
import type { Does } from './keys.ts'
import type { Rail } from './rail.ts'

type Props = { frame: Frame; act: Act; area: Rail['area']; does: Does; current?: Current; notices?: NoticeLine[] | null; calls?: CallLine[] | null; relay?: Relay; onRelay?: (does: string) => void }

export function Column({ frame, act, area, does, current = { room: '', at: null }, notices = null, calls = null, relay = null, onRelay }: Props) {
  const t = useT()
  const isNarrow = useNarrow()
  const nothing = () => undefined
  return (
    <ListColumn label={t(calls ? 'nav.calls' : notices ? 'nav.activity' : `nav.${area}`)} open onBack={() => act.go(area === 'teams' ? '/teams' : '/')}>
      {isNarrow ? null : <Area frame={frame} area={area} data={null} notices={notices} calls={calls} act={act} onWish={nothing} onCopy={nothing} onKey={(name, value) => does[name]?.(value)} barred={false} part="list" current={current} relay={relay} onRelay={onRelay} />}
    </ListColumn>
  )
}
